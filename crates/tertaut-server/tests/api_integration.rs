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

    let (status, chk_prod) = json_req(
        &app,
        "GET",
        &format!("/v1/checkout/product/{test_app_id}"),
        None,
    )
    .await;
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

    // 4. Dual-Track Webhook (Mayar) requires configured connector + valid signature, auto-issues license & deduplicates replay
    let webhook_secret = "whsec_integration_mayar_test";
    sqlx::query(
        "INSERT INTO billing_connectors (id, builder_id, provider, track, webhook_secret, api_key, enabled) VALUES ($1, $2, 'mayar', 'local_id', $3, '', TRUE)",
    )
    .bind(format!("bcn_{}", Uuid::now_v7()))
    .bind(test_builder_id)
    .bind(webhook_secret)
    .execute(&db)
    .await
    .unwrap();

    let ext_evt = format!("evt_mayar_{}", Uuid::new_v4().simple());
    let customer_email = format!(
        "buyer_{}@example.com",
        &Uuid::new_v4().simple().to_string()[..8]
    );
    let webhook_body = json!({
        "id": ext_evt,
        "type": "payment.completed",
        "data": { "amount": 299000, "currency": "IDR", "customer": { "email": customer_email }, "metadata": { "priceId": price_id } }
    });
    let webhook_raw = webhook_body.to_string();

    // Unsigned webhook must be rejected
    let (status, _) = json_req(
        &app,
        "POST",
        &format!("/v1/webhooks/mayar/{test_app_id}"),
        Some(webhook_body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    use hmac::{Hmac, Mac};
    use sha2::{Digest, Sha256};
    let mut mac = Hmac::<Sha256>::new_from_slice(webhook_secret.as_bytes()).unwrap();
    mac.update(webhook_raw.as_bytes());
    let sig_hex = hex::encode(mac.finalize().into_bytes());

    let (status, wh1) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/webhooks/mayar/{test_app_id}"),
        Some(webhook_body.clone()),
        &[("x-tertaut-signature", &sig_hex)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "webhook response: {wh1}");
    assert_eq!(wh1["action"], "issued");
    let license_key = wh1["licenseKey"].as_str().unwrap().to_string();

    let issued_max_seats: i32 =
        sqlx::query_scalar("SELECT max_seats FROM licenses WHERE license_key = $1")
            .bind(&license_key)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(issued_max_seats, 5);

    let (status, wh2) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/webhooks/mayar/{test_app_id}"),
        Some(webhook_body),
        &[("x-tertaut-signature", &sig_hex)],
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

    // 5b. Metering sync using lease payload license_id matches real license and deducts credit wallet
    sqlx::query(
        "INSERT INTO credit_wallets (id, app_id, customer_email, balance_credits) VALUES ($1, $2, $3, 100)",
    )
    .bind(Uuid::now_v7())
    .bind(&test_app_id)
    .bind(&customer_email)
    .execute(&db)
    .await
    .unwrap();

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

    let remaining_credits: i64 = sqlx::query_scalar(
        "SELECT balance_credits FROM credit_wallets WHERE app_id = $1 AND customer_email = $2",
    )
    .bind(&test_app_id)
    .bind(&customer_email)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(remaining_credits, 58);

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
    assert!(
        ag["responseToken"]
            .as_str()
            .unwrap()
            .starts_with("TAUT-RES-")
    );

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
    let act_id = pv["licenses"][0]["activations"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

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

    // 9. Signed Release & Tauri latest.json manifest
    sqlx::query(
        "INSERT INTO product_releases (id, app_id, version, platform, artifact_url, sha256, notes, requires_active_maintenance) VALUES ($1, $2, '1.2.0', 'windows', 'https://cdn.example.com/app-1.2.0.msi', 'deadbeef', 'Bugfixes', FALSE)",
    )
    .bind(Uuid::now_v7())
    .bind(&test_app_id)
    .execute(&db)
    .await
    .unwrap();

    let (status, latest) = json_req(
        &app,
        "GET",
        &format!("/v1/releases/{test_app_id}/latest.json"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "latest.json: {latest}");
    assert_eq!(latest["version"], "1.2.0");
    assert!(
        latest["platforms"]["windows"]["signature"]
            .as_str()
            .is_some()
    );
    assert!(latest["publicKeyB64"].as_str().is_some());

    // 10. SAML SSO ACS Callback creates session for active SCIM/directory user
    let idp_entity = format!("https://idp.example.com/{test_app_id}");
    let saml_email = format!(
        "sso_{}@example.com",
        &Uuid::new_v4().simple().to_string()[..8]
    );
    use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
    use openssl::{
        asn1::Asn1Time,
        bn::BigNum,
        hash::MessageDigest,
        pkey::PKey,
        rsa::Rsa,
        sign::Signer,
        x509::{X509Builder, X509NameBuilder},
    };

    let rsa = Rsa::generate(2048).unwrap();
    let pkey = PKey::from_rsa(rsa).unwrap();
    let mut x509_name = X509NameBuilder::new().unwrap();
    x509_name
        .append_entry_by_text("CN", "int-idp.example.com")
        .unwrap();
    let x509_name = x509_name.build();
    let mut cert_builder = X509Builder::new().unwrap();
    cert_builder.set_version(2).unwrap();
    let serial = BigNum::from_u32(1).unwrap().to_asn1_integer().unwrap();
    cert_builder.set_serial_number(&serial).unwrap();
    cert_builder.set_subject_name(&x509_name).unwrap();
    cert_builder.set_issuer_name(&x509_name).unwrap();
    cert_builder.set_pubkey(&pkey).unwrap();
    cert_builder
        .set_not_before(&Asn1Time::days_from_now(0).unwrap())
        .unwrap();
    cert_builder
        .set_not_after(&Asn1Time::days_from_now(30).unwrap())
        .unwrap();
    cert_builder.sign(&pkey, MessageDigest::sha256()).unwrap();
    let idp_cert_pem = String::from_utf8(cert_builder.build().to_pem().unwrap()).unwrap();

    sqlx::query(
        "INSERT INTO saml_configs (builder_id, idp_entity_id, idp_sso_url, idp_certificate_pem, enabled, allowed_domains) VALUES ($1, $2, 'https://idp.example.com/sso', $3, TRUE, ARRAY['example.com'])",
    )
    .bind(test_builder_id)
    .bind(&idp_entity)
    .bind(&idp_cert_pem)
    .execute(&db)
    .await
    .unwrap();

    // Unsigned SAMLResponse must be rejected (401)
    let unsigned_xml = format!(
        "<samlp:Response xmlns:samlp=\"urn:oasis:names:tc:SAML:2.0:protocol\" xmlns:saml=\"urn:oasis:names:tc:SAML:2.0:assertion\"><saml:Issuer>{idp_entity}</saml:Issuer><saml:Assertion ID=\"_a1\"><saml:Subject><saml:NameID>{saml_email}</saml:NameID></saml:Subject><saml:Conditions/></saml:Assertion></samlp:Response>"
    );
    let unsigned_b64 = B64.encode(unsigned_xml.as_bytes());
    let unsigned_form = format!(
        "SAMLResponse={}&RelayState=%2Fdashboard",
        unsigned_b64
            .replace('+', "%2B")
            .replace('/', "%2F")
            .replace('=', "%3D")
    );
    let unsigned_req = Request::builder()
        .method("POST")
        .uri("/api/auth/sso/saml2/callback")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(unsigned_form))
        .unwrap();
    let unsigned_resp = app.clone().oneshot(unsigned_req).await.unwrap();
    assert_eq!(unsigned_resp.status(), StatusCode::UNAUTHORIZED);

    // Signed SAMLResponse must succeed with 303 redirect + Set-Cookie
    let nb = (chrono::Utc::now() - chrono::Duration::minutes(1)).to_rfc3339();
    let noa = (chrono::Utc::now() + chrono::Duration::minutes(10)).to_rfc3339();
    let assertion_id = format!("_assert_int_{}", Uuid::new_v4().simple());
    let canonical_assertion = format!(
        "<saml:Assertion xmlns:saml=\"urn:oasis:names:tc:SAML:2.0:assertion\" ID=\"{assertion_id}\" Version=\"2.0\"><saml:Issuer>{idp_entity}</saml:Issuer><saml:Subject><saml:NameID>{saml_email}</saml:NameID></saml:Subject><saml:Conditions NotBefore=\"{nb}\" NotOnOrAfter=\"{noa}\"><saml:AudienceRestriction><saml:Audience>http://localhost:3000/v1/enterprise/saml/metadata</saml:Audience></saml:AudienceRestriction></saml:Conditions></saml:Assertion>"
    );
    let digest_b64 = B64.encode(
        openssl::hash::hash(MessageDigest::sha256(), canonical_assertion.as_bytes()).unwrap(),
    );
    let signed_info = format!(
        "<ds:SignedInfo xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\"><ds:CanonicalizationMethod Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"></ds:CanonicalizationMethod><ds:SignatureMethod Algorithm=\"http://www.w3.org/2001/04/xmldsig-more#rsa-sha256\"></ds:SignatureMethod><ds:Reference URI=\"#{assertion_id}\"><ds:Transforms><ds:Transform Algorithm=\"http://www.w3.org/2000/09/xmldsig#enveloped-signature\"></ds:Transform><ds:Transform Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"></ds:Transform></ds:Transforms><ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"></ds:DigestMethod><ds:DigestValue>{digest_b64}</ds:DigestValue></ds:Reference></ds:SignedInfo>"
    );
    let mut signer = Signer::new(MessageDigest::sha256(), &pkey).unwrap();
    signer.update(signed_info.as_bytes()).unwrap();
    let sig_b64 = B64.encode(signer.sign_to_vec().unwrap());

    let saml_xml = format!(
        "<samlp:Response xmlns:samlp=\"urn:oasis:names:tc:SAML:2.0:protocol\" ID=\"_resp_int_1\" Destination=\"http://localhost:3000/api/auth/sso/saml2/callback\" Version=\"2.0\"><saml:Issuer xmlns:saml=\"urn:oasis:names:tc:SAML:2.0:assertion\">{idp_entity}</saml:Issuer><saml:Assertion xmlns:saml=\"urn:oasis:names:tc:SAML:2.0:assertion\" ID=\"{assertion_id}\" Version=\"2.0\"><saml:Issuer>{idp_entity}</saml:Issuer><ds:Signature xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\">{signed_info}<ds:SignatureValue>{sig_b64}</ds:SignatureValue></ds:Signature><saml:Subject><saml:NameID>{saml_email}</saml:NameID></saml:Subject><saml:Conditions NotBefore=\"{nb}\" NotOnOrAfter=\"{noa}\"><saml:AudienceRestriction><saml:Audience>http://localhost:3000/v1/enterprise/saml/metadata</saml:Audience></saml:AudienceRestriction></saml:Conditions></saml:Assertion></samlp:Response>"
    );
    let saml_b64 = B64.encode(saml_xml.as_bytes());
    let form_body = format!(
        "SAMLResponse={}&RelayState=%2Fdashboard",
        saml_b64
            .replace('+', "%2B")
            .replace('/', "%2F")
            .replace('=', "%3D")
    );
    let saml_req = Request::builder()
        .method("POST")
        .uri("/api/auth/sso/saml2/callback")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(form_body.clone()))
        .unwrap();
    let saml_resp = app.clone().oneshot(saml_req).await.unwrap();
    assert_eq!(saml_resp.status(), StatusCode::SEE_OTHER);
    assert_eq!(
        saml_resp
            .headers()
            .get(axum::http::header::LOCATION)
            .and_then(|v| v.to_str().ok()),
        Some("/dashboard")
    );
    let set_cookie = saml_resp
        .headers()
        .get(axum::http::header::SET_COOKIE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(set_cookie.contains("session_token="));

    // Replaying the exact same SAMLResponse must be rejected (401)
    let replay_req = Request::builder()
        .method("POST")
        .uri("/api/auth/sso/saml2/callback")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(form_body.clone()))
        .unwrap();
    let replay_resp = app.clone().oneshot(replay_req).await.unwrap();
    assert_eq!(replay_resp.status(), StatusCode::UNAUTHORIZED);

    // 11. Reseller self-serve issue via x-tertaut-reseller-key & commission_bps
    let reseller_id = format!("rsl_int_{}", &Uuid::new_v4().simple().to_string()[..8]);
    let reseller_raw_key = format!("rsl_key_int_{}", Uuid::new_v4().simple());
    let reseller_key_hash = hex::encode(Sha256::digest(reseller_raw_key.as_bytes()));
    sqlx::query(
        "INSERT INTO reseller_orgs (id, parent_builder_id, name, contact_email, tier_level, allocated_seats, api_key_hash, commission_bps) VALUES ($1, $2, 'Partner Int', 'partner@example.com', 1, 10, $3, 2500)",
    )
    .bind(&reseller_id)
    .bind(test_builder_id)
    .bind(&reseller_key_hash)
    .execute(&db)
    .await
    .unwrap();

    let (status, rsl_me) = json_req_with_headers(
        &app,
        "GET",
        "/v1/reseller/me",
        None,
        &[("x-tertaut-reseller-key", &reseller_raw_key)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "reseller me: {rsl_me}");
    assert_eq!(rsl_me["status"], "BETA");
    assert_eq!(rsl_me["reseller"]["commissionBps"], 2500);

    let (status, rsl_issue) = json_req_with_headers(
        &app,
        "POST",
        &format!("/v1/reseller/orgs/{reseller_id}/issue"),
        Some(json!({
            "appId": test_app_id,
            "customerEmail": "resold@example.com",
            "maxSeats": 2
        })),
        &[("x-tertaut-reseller-key", &reseller_raw_key)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "reseller issue: {rsl_issue}");
    assert_eq!(rsl_issue["commissionBps"], 2500);
    assert_eq!(rsl_issue["usedSeats"], 2);
    assert!(rsl_issue["commissionAmountCents"].as_i64().unwrap_or(0) > 0);

    // 12. Auth providers discovery & Google OAuth sign-in URL generation (when configured)
    let (status, providers) = json_req(&app, "GET", "/v1/auth/providers", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(providers["emailPassword"], true);
    if providers["google"] == true {
        let (status, oauth_resp) = json_req(
            &app,
            "POST",
            "/api/auth/sign-in/social",
            Some(json!({ "provider": "google", "callbackURL": "/dashboard/products" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "google social init: {oauth_resp}");
        let auth_url = oauth_resp["url"].as_str().unwrap_or("");
        assert!(
            auth_url.contains("accounts.google.com"),
            "unexpected oauth url: {auth_url}"
        );
    }

    // 13. Password reset request endpoint is active
    let (status, reset_resp) = json_req(
        &app,
        "POST",
        "/api/auth/request-password-reset",
        Some(json!({ "email": "nonexistent@example.com", "redirectTo": "/login/" })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "request-password-reset: {reset_resp}"
    );

    // Cleanup test rows
    let _ = sqlx::query("DELETE FROM reseller_orgs WHERE id = $1")
        .bind(&reseller_id)
        .execute(&db)
        .await;
    let _ = sqlx::query(
        r#"DELETE FROM "session" WHERE user_id IN (SELECT id FROM "user" WHERE email = $1)"#,
    )
    .bind(&saml_email)
    .execute(&db)
    .await;
    let _ = sqlx::query(r#"DELETE FROM "user" WHERE email = $1"#)
        .bind(&saml_email)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM saml_configs WHERE builder_id = $1")
        .bind(test_builder_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM product_releases WHERE app_id = $1")
        .bind(&test_app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(&test_app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM vendor_subscriptions WHERE user_id = $1")
        .bind(test_builder_id.to_string())
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM builders WHERE id = $1")
        .bind(test_builder_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM billing_webhook_events WHERE external_event_id = $1")
        .bind(&ext_evt)
        .execute(&db)
        .await;
}
