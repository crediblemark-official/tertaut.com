use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use sqlx::postgres::PgPoolOptions;
use tertaut_core::{
    OfflineVerifyContext, SignedLicenseLease, verify_lease_offline, verifying_key_from_b64,
};
use tertaut_server::{auth::init_auth, config::Config, routes::build_router, state::AppState};
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_app() -> Option<(axum::Router, sqlx::PgPool)> {
    let cfg = Config::from_env();
    let Ok(db) = PgPoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await
    else {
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
) -> (StatusCode, Value, String) {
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
    let cookie = resp
        .headers()
        .get_all(axum::http::header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .filter_map(|s| s.split(';').next())
        .collect::<Vec<_>>()
        .join("; ");
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    let val: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, val, cookie)
}

#[tokio::test]
async fn customers_entitlements_webhook_sync_and_lease_ttl_policy() {
    let Some((app, db)) = setup_app().await else {
        eprintln!("Skipping Postgres integration test: DATABASE_URL unreachable");
        return;
    };

    let app_id = format!("app_ent_{}", &Uuid::new_v4().simple().to_string()[..8]);
    let builder_id = Uuid::new_v4();
    let api_key = format!("tt_live_{}", Uuid::new_v4().simple());

    sqlx::query(
        "INSERT INTO builders (id, api_key, email, name) VALUES ($1, $2, $3, 'Ent Test') ON CONFLICT DO NOTHING",
    )
    .bind(builder_id)
    .bind(format!("bld_ent_{}", Uuid::new_v4().simple()))
    .bind(format!("ent_builder_{}@test.local", Uuid::new_v4().simple()))
    .execute(&db)
    .await
    .unwrap();

    sqlx::query(
        r#"
        INSERT INTO projects (id, api_key, builder_id, name, slug, mode, app_type, product_mode, billing_track, lease_ttl_policy, lease_max_days)
        VALUES ($1, $2, $3, 'Ent App', $4, 'live', 'desktop_onprem', 'hybrid', 'managed_mor', 'sync_subscription', 7)
        "#,
    )
    .bind(&app_id)
    .bind(&api_key)
    .bind(builder_id)
    .bind(format!("ent-slug-{}", Uuid::new_v4().simple()))
    .execute(&db)
    .await
    .unwrap();

    let price_id = format!("prc_{}", Uuid::now_v7());
    let ent_id = format!("ent_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let oe_id = format!("ofe_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let lic_id = format!("lic_{}", Uuid::new_v4().simple());
    let lic_key = format!("TT-ENT-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let cus_email = format!(
        "cus_{}@acme.test",
        &Uuid::new_v4().simple().to_string()[..8]
    );

    sqlx::query(
        "INSERT INTO product_prices (id, app_id, name, pricing_model, billing_interval, amount_idr, amount_usd_cents) VALUES ($1, $2, 'Pro Monthly', 'subscription', 'month', 149000, 999)",
    )
    .bind(&price_id)
    .bind(&app_id)
    .execute(&db)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO entitlements (id, app_id, key, name, description) VALUES ($1, $2, 'pro_features', 'Pro Features', 'Full access')",
    )
    .bind(&ent_id)
    .bind(&app_id)
    .execute(&db)
    .await
    .unwrap();

    sqlx::query(
        "INSERT INTO offering_entitlements (id, app_id, price_id, entitlement_id, quota_amount, auto_issue_license) VALUES ($1, $2, $3, $4, 100000, TRUE)",
    )
    .bind(&oe_id)
    .bind(&app_id)
    .bind(&price_id)
    .bind(&ent_id)
    .execute(&db)
    .await
    .unwrap();

    let sub_expires = chrono::Utc::now() + chrono::Duration::days(30);
    sqlx::query(
        "INSERT INTO licenses (id, app_id, license_key, customer_email, status, max_seats, expires_at, grace_period_days) VALUES ($1, $2, $3, $4, 'ACTIVE', 3, $5, 3)",
    )
    .bind(&lic_id)
    .bind(&app_id)
    .bind(&lic_key)
    .bind(&cus_email)
    .bind(sub_expires)
    .execute(&db)
    .await
    .unwrap();

    // HTTP Webhook roundtrip with HMAC signature -> syncs customer & entitlement
    let webhook_secret = "whsec_ent_test_123";
    sqlx::query(
        "INSERT INTO billing_connectors (id, builder_id, provider, track, webhook_secret, enabled) VALUES ($1, $2, 'mayar', 'indonesia', $3, TRUE)",
    )
    .bind(format!("bc_{}", Uuid::now_v7()))
    .bind(builder_id)
    .bind(webhook_secret)
    .execute(&db)
    .await
    .unwrap();

    let wh_evt_id = format!("evt_http_{}", &Uuid::new_v4().simple().to_string()[..8]);
    let wh_email = format!("wh_{}@acme.test", &Uuid::new_v4().simple().to_string()[..8]);
    let wh_body = json!({
        "id": wh_evt_id,
        "type": "payment.completed",
        "data": {
            "amount": 149000,
            "currency": "IDR",
            "customer": { "email": wh_email },
            "metadata": { "price_id": price_id }
        }
    });
    let mut mac = Hmac::<Sha256>::new_from_slice(webhook_secret.as_bytes()).unwrap();
    mac.update(wh_body.to_string().as_bytes());
    let sig_hex = hex::encode(mac.finalize().into_bytes());

    let (wh_status, wh_resp, _) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/webhooks/mayar/{app_id}"),
        Some(wh_body),
        &[("x-tertaut-signature", &sig_hex)],
    )
    .await;
    assert_eq!(wh_status, StatusCode::OK, "http webhook: {wh_resp}");
    assert_eq!(wh_resp["action"], "issued");

    let (wh_cus_status, wh_cus_info, _) = json_req_with_headers(
        &app,
        "GET",
        &format!("/v1/customers/{wh_email}/entitlements"),
        None,
        &[("x-tertaut-api-key", &api_key)],
    )
    .await;
    assert_eq!(wh_cus_status, StatusCode::OK);
    assert_eq!(wh_cus_info["entitlements"][0]["key"], "pro_features");
    assert_eq!(wh_cus_info["entitlements"][0]["status"], "ACTIVE");

    // Direct sync + Lease TTL cap verification
    tertaut_server::routes::entitlements::sync_entitlements_from_webhook(
        &db,
        &app_id,
        &cus_email,
        Some(&lic_key),
        Some(&price_id),
        "evt_sync_1",
        "issued",
    )
    .await
    .unwrap();

    let uri = format!("/v1/customers/{cus_email}/entitlements");
    let (status, info, _) =
        json_req_with_headers(&app, "GET", &uri, None, &[("x-tertaut-api-key", &api_key)]).await;
    assert_eq!(status, StatusCode::OK, "customer entitlements: {info}");
    assert_eq!(info["entitlements"][0]["key"], "pro_features");
    assert_eq!(info["entitlements"][0]["status"], "ACTIVE");
    assert_eq!(info["licenses"].as_array().unwrap().len(), 1);

    let (act_status, act_resp, _) = json_req_with_headers(
        &app,
        "POST",
        "/v1/licenses/activate",
        Some(json!({
            "licenseKey": lic_key,
            "hwidHash": "hwid_test_lease_cap",
            "format": "json"
        })),
        &[],
    )
    .await;
    assert_eq!(act_status, StatusCode::OK, "activate: {act_resp}");
    let signed_lease: SignedLicenseLease =
        serde_json::from_value(act_resp["signedLease"].clone()).unwrap();
    let pk = verifying_key_from_b64(act_resp["publicKeyB64"].as_str().unwrap()).unwrap();
    let verified = verify_lease_offline(
        &pk,
        &signed_lease,
        &OfflineVerifyContext {
            now: chrono::Utc::now(),
            current_hwid: Some("hwid_test_lease_cap".into()),
            current_domain: None,
            last_known_clock: None,
            app_build_date: None,
        },
    )
    .unwrap();
    let lease_exp = verified.payload.expires_at.expect("lease expires_at");
    assert!(
        lease_exp <= chrono::Utc::now() + chrono::Duration::days(8),
        "expected lease_exp capped near 7 days, got {lease_exp}"
    );

    tertaut_server::routes::entitlements::sync_entitlements_from_webhook(
        &db,
        &app_id,
        &cus_email,
        Some(&lic_key),
        Some(&price_id),
        "evt_sync_2",
        "revoked",
    )
    .await
    .unwrap();

    let (status2, info2, _) =
        json_req_with_headers(&app, "GET", &uri, None, &[("x-tertaut-api-key", &api_key)]).await;
    assert_eq!(status2, StatusCode::OK);
    assert_eq!(info2["entitlements"][0]["status"], "REVOKED");

    // Cleanup
    let _ = sqlx::query("DELETE FROM billing_webhook_events WHERE external_event_id = $1")
        .bind(&wh_evt_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM billing_connectors WHERE builder_id = $1")
        .bind(builder_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM license_activations WHERE license_id = $1")
        .bind(&lic_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM licenses WHERE app_id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM customer_entitlements WHERE app_id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM offering_entitlements WHERE app_id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM entitlements WHERE app_id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM customers WHERE app_id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM product_prices WHERE id = $1")
        .bind(&price_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM builders WHERE id = $1")
        .bind(builder_id)
        .execute(&db)
        .await;
}

#[tokio::test]
async fn authenticated_vendor_crud_for_entitlements_offerings_and_customers() {
    let Some((app, db)) = setup_app().await else {
        eprintln!("Skipping Postgres integration test: DATABASE_URL unreachable");
        return;
    };

    let vendor_email = format!(
        "vendor_{}@test.local",
        &Uuid::new_v4().simple().to_string()[..8]
    );
    let (su_status, su_resp, cookie) = json_req_with_headers(
        &app,
        "POST",
        "/api/auth/sign-up/email",
        Some(json!({
            "email": vendor_email,
            "password": "TestPassword123!",
            "name": "Vendor CRUD Test"
        })),
        &[],
    )
    .await;
    assert_eq!(su_status, StatusCode::OK, "sign-up: {su_resp}");
    assert!(!cookie.is_empty(), "expected session cookie");

    // 1. Create product via authenticated API with productMode & billingTrack
    let (prod_status, prod_resp, _) = json_req_with_headers(
        &app,
        "POST",
        "/v1/products",
        Some(json!({
            "name": "CRUD SaaS App",
            "slug": format!("crud-saas-{}", &Uuid::new_v4().simple().to_string()[..6]),
            "appType": "saas_web",
            "productMode": "saas_entitlement",
            "billingTrack": "managed_mor",
            "priceCents": 99000,
            "currency": "IDR"
        })),
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(prod_status, StatusCode::OK, "create product: {prod_resp}");
    let app_id = prod_resp["id"].as_str().unwrap().to_string();

    // 2. Create & List Entitlements
    let (ent_status, ent_resp, _) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/products/{app_id}/entitlements"),
        Some(json!({
            "key": "ai_tokens",
            "name": "AI Tokens",
            "description": "Monthly AI quota"
        })),
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(ent_status, StatusCode::OK, "create entitlement: {ent_resp}");
    let ent_id = ent_resp["id"].as_str().unwrap().to_string();

    let (list_ent_status, list_ent_resp, _) = json_req_with_headers(
        &app,
        "GET",
        &format!("/v1/products/{app_id}/entitlements"),
        None,
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(list_ent_status, StatusCode::OK);
    let entitlements = list_ent_resp["entitlements"].as_array().unwrap();
    assert_eq!(entitlements.len(), 2);
    assert!(entitlements.iter().any(|e| e["key"] == "pro_access"));
    assert!(entitlements.iter().any(|e| e["key"] == "ai_tokens"));

    // 3. Create Price & Map Offering -> Entitlement
    let (prc_status, prc_resp, _) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/products/{app_id}/prices"),
        Some(json!({
            "name": "Pro Plan",
            "pricingModel": "subscription",
            "billingInterval": "month",
            "amountIdr": 149000,
            "amountUsdCents": 999
        })),
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(prc_status, StatusCode::OK, "create price: {prc_resp}");
    let price_id = prc_resp["id"].as_str().unwrap().to_string();

    let (map_status, _, _) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/products/{app_id}/offerings/{price_id}/entitlements"),
        Some(json!({
            "entitlementId": ent_id,
            "quotaAmount": 50000,
            "autoIssueLicense": false
        })),
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(map_status, StatusCode::OK);

    let (list_map_status, list_map_resp, _) = json_req_with_headers(
        &app,
        "GET",
        &format!("/v1/products/{app_id}/offerings/{price_id}/entitlements"),
        None,
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(list_map_status, StatusCode::OK);
    assert_eq!(list_map_resp["mappings"][0]["quotaAmount"], 50000);

    // 4. Upsert Customer, Grant & Revoke Entitlement, Inspect Customer 360
    let (cus_status, cus_resp, _) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/products/{app_id}/customers"),
        Some(json!({
            "email": "budi@acme.id",
            "externalUserId": "usr_budi_01",
            "name": "Budi"
        })),
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(cus_status, StatusCode::OK, "upsert customer: {cus_resp}");
    let customer_id = cus_resp["id"].as_str().unwrap().to_string();

    let (grant_status, _, _) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/products/{app_id}/customers/{customer_id}/entitlements"),
        Some(json!({ "entitlementId": ent_id, "sourceType": "manual" })),
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(grant_status, StatusCode::OK);

    let (detail_status, detail_resp, _) = json_req_with_headers(
        &app,
        "GET",
        &format!("/v1/products/{app_id}/customers/{customer_id}"),
        None,
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(detail_status, StatusCode::OK);
    assert_eq!(detail_resp["customer"]["externalUserId"], "usr_budi_01");
    assert_eq!(detail_resp["entitlements"][0]["status"], "ACTIVE");

    let (rev_status, _, _) = json_req_with_headers(
        &app,
        "DELETE",
        &format!("/v1/products/{app_id}/customers/{customer_id}/entitlements/{ent_id}"),
        None,
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(rev_status, StatusCode::OK);

    // 5. Delete mapping & entitlement
    let (del_map_status, _, _) = json_req_with_headers(
        &app,
        "DELETE",
        &format!("/v1/products/{app_id}/offerings/{price_id}/entitlements/{ent_id}"),
        None,
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(del_map_status, StatusCode::OK);

    let (del_ent_status, _, _) = json_req_with_headers(
        &app,
        "DELETE",
        &format!("/v1/products/{app_id}/entitlements/{ent_id}"),
        None,
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(del_ent_status, StatusCode::OK);

    // 5. Headless API-Key-Only Config Sync, Verify & Anti-IDOR (tanpa cookie session)
    let api_key = prod_resp["apiKey"].as_str().unwrap().to_string();
    let (sync_status, sync_resp, _) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/products/{app_id}/sync"),
        Some(json!({
            "entitlements": [
                { "key": "team_seats", "name": "Team Seats" }
            ],
            "prices": [
                {
                    "name": "Team Plan",
                    "pricingModel": "subscription",
                    "billingInterval": "month",
                    "amountIdr": 299000,
                    "amountUsdCents": 1999,
                    "maxSeats": 5,
                    "entitlementKeys": ["team_seats"],
                    "autoIssueLicense": true
                }
            ]
        })),
        &[("x-tertaut-api-key", &api_key)],
    )
    .await;
    assert_eq!(sync_status, StatusCode::OK, "sync via api key: {sync_resp}");
    assert_eq!(sync_resp["synced"], true);
    assert_eq!(sync_resp["authMode"], "api_key");

    let (verify_status, verify_resp, _) = json_req_with_headers(
        &app,
        "GET",
        &format!("/v1/products/{app_id}/verify"),
        None,
        &[("x-tertaut-api-key", &api_key)],
    )
    .await;
    assert_eq!(
        verify_status,
        StatusCode::OK,
        "verify via api key: {verify_resp}"
    );
    assert_eq!(verify_resp["verified"], true);
    assert_eq!(verify_resp["checks"]["hasApiKeyAccess"], true);
    assert_eq!(verify_resp["checks"]["hasPublicKey"], true);
    assert!(
        verify_resp["mappings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["featureKey"] == "team_seats" && m["autoIssueLicense"] == true)
    );

    // Bearer token format & invalid key anti-IDOR check
    let bearer_header = format!("Bearer {api_key}");
    let (coupon_status, _, _) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/products/{app_id}/coupons"),
        Some(json!({
            "code": "HEADLESS20",
            "discountType": "percent",
            "discountValue": 20
        })),
        &[("authorization", &bearer_header)],
    )
    .await;
    assert_eq!(coupon_status, StatusCode::OK);

    let (bad_key_status, _, _) = json_req_with_headers(
        &app,
        "GET",
        &format!("/v1/products/{app_id}/verify"),
        None,
        &[("x-tertaut-api-key", "tt_live_wrong_key_for_idor_check")],
    )
    .await;
    assert_eq!(bad_key_status, StatusCode::UNAUTHORIZED);

    // 6. Account Profile, /pay/ vendorBranding, Sessions & Team Collaborators
    let (prof_upd_st, prof_upd_val, _) = json_req_with_headers(
        &app,
        "PATCH",
        "/v1/account/profile",
        Some(json!({
            "businessName": "Studio Nusantara",
            "supportEmail": "help@nusantara.id",
            "invoiceFooter": "Garansi 14 hari"
        })),
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(
        prof_upd_st,
        StatusCode::OK,
        "update profile: {prof_upd_val}"
    );
    assert_eq!(prof_upd_val["profile"]["businessName"], "Studio Nusantara");

    let (chk_prod_st, chk_prod_val, _) = json_req_with_headers(
        &app,
        "GET",
        &format!("/v1/checkout/product/{app_id}"),
        None,
        &[],
    )
    .await;
    assert_eq!(chk_prod_st, StatusCode::OK);
    assert_eq!(
        chk_prod_val["vendorBranding"]["businessName"],
        "Studio Nusantara"
    );
    assert_eq!(
        chk_prod_val["vendorBranding"]["supportEmail"],
        "help@nusantara.id"
    );

    let (sess_st, sess_val, _) = json_req_with_headers(
        &app,
        "GET",
        "/v1/account/sessions",
        None,
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(sess_st, StatusCode::OK, "sessions: {sess_val}");
    assert!(!sess_val["sessions"].as_array().unwrap().is_empty());

    let (team_inv_st, team_inv_val, _) = json_req_with_headers(
        &app,
        "POST",
        "/v1/account/team",
        Some(json!({ "email": "partner@nusantara.id", "role": "finance" })),
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(team_inv_st, StatusCode::OK, "invite team: {team_inv_val}");
    let member_id = team_inv_val["member"]["id"].as_str().unwrap().to_string();

    let (team_del_st, _, _) = json_req_with_headers(
        &app,
        "DELETE",
        &format!("/v1/account/team/{member_id}"),
        None,
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(team_del_st, StatusCode::OK);

    // Cleanup
    let _ = sqlx::query("DELETE FROM customer_entitlements WHERE app_id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM customers WHERE app_id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM product_prices WHERE app_id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query(
        r#"DELETE FROM "session" WHERE user_id IN (SELECT id FROM "user" WHERE email = $1)"#,
    )
    .bind(&vendor_email)
    .execute(&db)
    .await;
    let _ = sqlx::query(r#"DELETE FROM "user" WHERE email = $1"#)
        .bind(&vendor_email)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM builders WHERE LOWER(email) = LOWER($1)")
        .bind(&vendor_email)
        .execute(&db)
        .await;
}
