use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use tertaut_core::{
    AirGapChallenge, OfflineVerifyContext, SignedLicenseLease, UsageMeterBatch, UsageMeterEvent,
    verify_lease_offline, verifying_key_from_b64,
};
use tertaut_server::{auth::init_auth, config::Config, routes::build_router, state::AppState};
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_app() -> Option<(axum::Router, sqlx::PgPool)> {
    let cfg = Config::from_env();
    let Ok(db) = PgPoolOptions::new().max_connections(5).connect(&cfg.database_url).await else {
        return None;
    };
    sqlx::migrate!("./migrations").run(&db).await.ok()?;
    let auth = init_auth(&cfg).await.ok()?;
    let state = AppState::new(db.clone(), cfg, auth);
    Some((build_router(state), db))
}

async fn json_req_with_headers(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    headers: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        builder = builder.header(*k, *v);
    }
    let req = if let Some(b) = body {
        builder = builder.header("content-type", "application/json");
        builder.body(Body::from(b.to_string())).unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    let val: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, val)
}

async fn json_req(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    json_req_with_headers(app, method, uri, body, &[]).await
}

#[tokio::test]
async fn end_to_end_licensing_webhook_floating_airgap_and_portal() {
    let Some((app, db)) = setup_app().await else {
        eprintln!("Skipping Postgres integration test: DATABASE_URL unreachable");
        return;
    };

    // 1. Health check
    let (status, health) = json_req(&app, "GET", "/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["ok"], true);

    // 2. Unauthenticated vendor route must reject with 401
    let (status, _) = json_req(&app, "GET", "/v1/products", None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // 3. Ensure a test project & Scale subscription exist
    let test_app_id = format!("app_int_{}", &Uuid::new_v4().simple().to_string()[..8]);
    let test_builder_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO builders (id, api_key, email, name) VALUES ($1, $2, $3, 'Int Test') ON CONFLICT DO NOTHING",
    )
    .bind(test_builder_id)
    .bind(format!("bld_int_{}", Uuid::new_v4().simple()))
    .bind(format!("builder_{}@test.local", Uuid::new_v4().simple()))
    .execute(&db)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO vendor_subscriptions (user_id, plan_tier, status) VALUES ($1, 'scale', 'active') ON CONFLICT (user_id) DO UPDATE SET plan_tier = 'scale'",
    )
    .bind(test_builder_id.to_string())
    .execute(&db)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO projects (id, api_key, builder_id, name, slug, mode, app_type) VALUES ($1, $2, $3, 'Int App', $4, 'live', 'desktop_onprem')",
    )
    .bind(&test_app_id)
    .bind(format!("tt_live_{}", Uuid::new_v4().simple()))
    .bind(test_builder_id)
    .bind(format!("slug-{}", Uuid::new_v4().simple()))
    .execute(&db)
    .await
    .unwrap();

    // 3b. Checkout product metadata + multi-plan prices & coupon validation
    let price_id = format!("prc_{}", Uuid::now_v7());
    let coupon_id = format!("cpn_{}", Uuid::now_v7());
    sqlx::query(
        "INSERT INTO product_prices (id, app_id, name, pricing_model, amount_idr, amount_usd_cents, license_type, max_seats) VALUES ($1, $2, 'Pro Lifetime', 'one_time', 300000, 2000, 'node_locked', 5)",
    )
    .bind(&price_id)
    .bind(&test_app_id)
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO product_coupons (id, app_id, code, discount_type, discount_value, max_redemptions) VALUES ($1, $2, 'HEMAT20', 'percent', 20, 10)",
    )
    .bind(&coupon_id)
    .bind(&test_app_id)
    .execute(&db)
    .await
    .unwrap();

    let (status, chk_prod) = json_req(&app, "GET", &format!("/v1/checkout/product/{test_app_id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(chk_prod["appId"], test_app_id);
    assert_eq!(chk_prod["prices"].as_array().unwrap().len(), 1);

    let (status, cp_res) = json_req(
        &app,
        "POST",
        "/v1/checkout/validate-coupon",
        Some(json!({
            "appId": test_app_id,
            "priceId": price_id,
            "code": "HEMAT20",
            "currency": "IDR",
            "quantity": 1
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "coupon resp: {cp_res}");
    assert_eq!(cp_res["listAmount"], 300000);
    assert_eq!(cp_res["discountAmount"], 60000);
    assert_eq!(cp_res["finalAmount"], 240000);

    // 4. Dual-Track Webhook (Mayar) auto-issues license & deduplicates replay
    let ext_evt = format!("evt_mayar_{}", Uuid::new_v4().simple());
    let customer_email = format!("buyer_{}@example.com", &Uuid::new_v4().simple().to_string()[..8]);
    let webhook_body = json!({
        "id": ext_evt,
        "type": "payment.completed",
        "data": { "amount": 299000, "currency": "IDR", "customer": { "email": customer_email } }
    });

    let (status, wh1) = json_req(
        &app,
        "POST",
        &format!("/v1/webhooks/mayar/{test_app_id}"),
        Some(webhook_body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "webhook response: {wh1}");
    assert_eq!(wh1["action"], "issued");
    let license_key = wh1["licenseKey"].as_str().unwrap().to_string();

    let (status, wh2) = json_req(
        &app,
        "POST",
        &format!("/v1/webhooks/mayar/{test_app_id}"),
        Some(webhook_body),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(wh2["deduplicated"], true);

    // 5. Activate license & verify Ed25519 lease offline in Rust core
    let hwid = "hwid_integration_001";
    let (status, act_resp) = json_req(
        &app,
        "POST",
        "/v1/licenses/activate",
        Some(json!({
            "licenseKey": license_key,
            "hwidHash": hwid,
            "deviceName": "Test Workstation",
            "format": "json"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "activate resp: {act_resp}");
    let pub_b64 = act_resp["publicKeyB64"].as_str().unwrap();
    let signed_lease: SignedLicenseLease =
        serde_json::from_value(act_resp["signedLease"].clone()).unwrap();
    let vk = verifying_key_from_b64(pub_b64).unwrap();
    let verified = verify_lease_offline(
        &vk,
        &signed_lease,
        &OfflineVerifyContext {
            current_hwid: Some(hwid.into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(verified.payload.hwid.as_deref(), Some(hwid));

    // 5b. Metering sync using lease payload license_id matches real license
    let batch = UsageMeterBatch {
        events: vec![UsageMeterEvent {
            event_id: Uuid::now_v7(),
            license_id: verified.payload.license_id,
            hwid: Some(hwid.into()),
            metric_key: "tokens_used".into(),
            delta: 42,
            recorded_at: chrono::Utc::now(),
        }],
        client_timestamp: chrono::Utc::now(),
    };
    let (status, mtr) = json_req(
        &app,
        "POST",
        "/v1/metering/sync",
        Some(serde_json::to_value(batch).unwrap()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "metering resp: {mtr}");
    assert_eq!(mtr["syncedEvents"], 1);

    // 6. Floating heartbeat & release
    let (status, hb) = json_req(
        &app,
        "POST",
        "/v1/licenses/floating/heartbeat",
        Some(json!({ "licenseKey": license_key, "hwidHash": hwid })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "hb resp: {hb}");
    let lease_key = hb["leaseKey"].as_str().unwrap();

    let (status, rel) = json_req(
        &app,
        "POST",
        "/v1/licenses/floating/release",
        Some(json!({ "licenseKey": license_key, "hwidHash": hwid, "leaseKey": lease_key })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(rel["released"], true);

    // 7. Air-gapped challenge-response exchange & replay rejection
    let challenge = AirGapChallenge {
        challenge_id: Uuid::new_v4(),
        product_id: Uuid::new_v5(&Uuid::NAMESPACE_OID, test_app_id.as_bytes()),
        license_key: license_key.clone(),
        hwid: hwid.into(),
        nonce: "n_123".into(),
        created_at: chrono::Utc::now(),
    };
    let challenge_token = challenge.encode_token().unwrap();
    let (status, ag) = json_req(
        &app,
        "POST",
        "/v1/licenses/airgap/exchange",
        Some(json!({ "challengeToken": challenge_token })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "airgap resp: {ag}");
    assert!(ag["responseToken"].as_str().unwrap().starts_with("TAUT-RES-"));

    let (status, _) = json_req(
        &app,
        "POST",
        "/v1/licenses/airgap/exchange",
        Some(json!({ "challengeToken": challenge_token })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 8. Portal magic link + single-use verify + Bearer-authenticated unlink
    let (status, ml) = json_req(
        &app,
        "POST",
        "/v1/portal/magic-link",
        Some(json!({ "email": customer_email })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let dev_tok = ml["devToken"].as_str().unwrap();
    let (status, pv) = json_req(
        &app,
        "POST",
        "/v1/portal/verify",
        Some(json!({ "token": dev_tok })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "portal verify: {pv}");
    let portal_token = pv["portalSessionToken"].as_str().unwrap().to_string();
    let act_id = pv["licenses"][0]["activations"][0]["id"].as_str().unwrap().to_string();

    // Replay of magic link must fail
    let (status, _) = json_req(
        &app,
        "POST",
        "/v1/portal/verify",
        Some(json!({ "token": dev_tok })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Unlink without Bearer token must fail
    let (status, _) = json_req(
        &app,
        "DELETE",
        &format!("/v1/portal/activations/{act_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Unlink with Bearer token succeeds
    let auth_header = format!("Bearer {portal_token}");
    let (status, unlinked) = json_req_with_headers(
        &app,
        "DELETE",
        &format!("/v1/portal/activations/{act_id}"),
        None,
        &[("authorization", &auth_header)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "unlink: {unlinked}");
    assert_eq!(unlinked["unlinked"], true);

    // Cleanup test rows
    let _ = sqlx::query("DELETE FROM projects WHERE id = $1").bind(&test_app_id).execute(&db).await;
    let _ = sqlx::query("DELETE FROM vendor_subscriptions WHERE user_id = $1").bind(test_builder_id.to_string()).execute(&db).await;
    let _ = sqlx::query("DELETE FROM builders WHERE id = $1").bind(test_builder_id).execute(&db).await;
    let _ = sqlx::query("DELETE FROM billing_webhook_events WHERE external_event_id = $1").bind(&ext_evt).execute(&db).await;
}
