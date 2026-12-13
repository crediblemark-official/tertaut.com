use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use tertaut_server::{auth::init_auth, config::Config, routes::build_router, state::AppState};
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_app_with_admin(admin_email: &str) -> Option<(axum::Router, sqlx::PgPool)> {
    let mut cfg = Config::from_env();
    cfg.sandbox_mode = true;
    cfg.admin_emails = vec![admin_email.to_ascii_lowercase()];

    let db = match PgPoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await
    {
        Ok(pool) => pool,
        Err(err) => {
            eprintln!("PG connect error: {err}");
            return None;
        }
    };
    if let Err(err) = sqlx::migrate!("./migrations").run(&db).await {
        panic!("Migration 0022/0023 error: {err}");
    }
    let auth = match init_auth(&cfg).await {
        Ok(a) => a,
        Err(err) => panic!("init_auth error: {err}"),
    };
    let state = AppState::new(db.clone(), cfg, auth);
    Some((build_router(state), db))
}

async fn json_req(
    app: &axum::Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
    cookie: Option<&str>,
) -> (StatusCode, Value, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        builder = builder.header("cookie", c);
    }
    let req = if let Some(b) = body {
        builder = builder.header("content-type", "application/json");
        builder.body(Body::from(b.to_string())).unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let set_cookie = resp
        .headers()
        .get_all(axum::http::header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .filter_map(|s| s.split(';').next())
        .collect::<Vec<_>>()
        .join("; ");
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    let val: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    (status, val, set_cookie)
}

async fn signup_user(
    app: &axum::Router,
    db: &sqlx::PgPool,
    email: &str,
    name: &str,
    verified: bool,
) -> String {
    let (st, _, cookie) = json_req(
        app,
        "POST",
        "/api/auth/sign-up/email",
        Some(json!({ "email": email, "password": "TestPassword123!", "name": name })),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "signup failed for {email}");
    if verified {
        sqlx::query(r#"UPDATE "user" SET email_verified = true WHERE email = $1"#)
            .bind(email)
            .execute(db)
            .await
            .unwrap();
    }
    cookie
}

#[tokio::test]
async fn team_invites_rbac_saml_domains_and_guards() {
    let suffix = &Uuid::new_v4().simple().to_string()[..8];
    let admin_email = format!("admin_{suffix}@test.local");
    let Some((app, db)) = setup_app_with_admin(&admin_email).await else {
        eprintln!("Skipping Postgres integration test: DATABASE_URL unreachable");
        return;
    };

    let owner_email = format!("owner_{suffix}@test.local");
    let dev_email = format!("dev_{suffix}@test.local");
    let fin_email = format!("fin_{suffix}@test.local");

    let admin_cookie = signup_user(&app, &db, &admin_email, "Admin", true).await;
    let owner_cookie = signup_user(&app, &db, &owner_email, "Owner Studio", true).await;
    let dev_cookie_unverified = signup_user(&app, &db, &dev_email, "Dev Collaborator", false).await;
    let fin_cookie = signup_user(&app, &db, &fin_email, "Finance Collaborator", true).await;

    // 1. Admin configures platform settings (morFeeBps & minPayoutIdr)
    let (st, settings_upd, _) = json_req(
        &app,
        "PATCH",
        "/v1/admin/settings",
        Some(json!({ "morFeeBps": 450, "minPayoutIdr": 75000 })),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(
        st,
        StatusCode::OK,
        "admin settings PATCH failed: {settings_upd}"
    );

    let (st, settings_res, _) =
        json_req(&app, "GET", "/v1/admin/settings", None, Some(&admin_cookie)).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(settings_res["settings"]["morFeeBps"], 450);

    // 2. Owner creates a product -> ensures builders row is provisioned
    let (st, prod_res, _) = json_req(
        &app,
        "POST",
        "/v1/products",
        Some(json!({ "name": format!("TestApp {suffix}"), "slug": format!("testapp-{suffix}") })),
        Some(&owner_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "create product failed: {prod_res}");
    let app_id = prod_res["id"].as_str().unwrap().to_string();

    // 3. Disabled USDC payout must fail with 400
    let (st, usdc_res, _) = json_req(
        &app,
        "POST",
        "/v1/account/payouts",
        Some(json!({
            "amountCents": 100000,
            "destinationType": "usdc",
            "destinationLabel": "0x1234"
        })),
        Some(&owner_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "usdc must reject: {usdc_res}");

    // 4. Team invite flow & RBAC enforcement
    let (st, inv_dev, _) = json_req(
        &app,
        "POST",
        "/v1/account/team",
        Some(json!({ "email": dev_email, "role": "developer" })),
        Some(&owner_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let dev_token = inv_dev["inviteToken"].as_str().unwrap().to_string();

    // Unverified dev cannot accept invite
    let (st, _, _) = json_req(
        &app,
        "POST",
        "/v1/account/team/accept",
        Some(json!({ "token": dev_token })),
        Some(&dev_cookie_unverified),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    sqlx::query(r#"UPDATE "user" SET email_verified = true WHERE email = $1"#)
        .bind(&dev_email)
        .execute(&db)
        .await
        .unwrap();

    let (st, acc_dev, _) = json_req(
        &app,
        "POST",
        "/v1/account/team/accept",
        Some(json!({ "token": dev_token })),
        Some(&dev_cookie_unverified),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(acc_dev["accepted"], true);
    assert_eq!(acc_dev["role"], "developer");

    // Developer can issue license / access dev routes, but cannot read ledger or delete product
    let (st, _, _) = json_req(
        &app,
        "GET",
        "/v1/account/ledger",
        None,
        Some(&dev_cookie_unverified),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, _, _) = json_req(
        &app,
        "DELETE",
        &format!("/v1/products/{app_id}"),
        None,
        Some(&dev_cookie_unverified),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // Owner invites finance user -> finance accepts -> can read ledger, cannot create product
    let (st, inv_fin, _) = json_req(
        &app,
        "POST",
        "/v1/account/team",
        Some(json!({ "email": fin_email, "role": "finance" })),
        Some(&owner_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let fin_token = inv_fin["inviteToken"].as_str().unwrap().to_string();

    let (st, _, _) = json_req(
        &app,
        "POST",
        "/v1/account/team/accept",
        Some(json!({ "token": fin_token })),
        Some(&fin_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, _, _) = json_req(&app, "GET", "/v1/account/ledger", None, Some(&fin_cookie)).await;
    assert_eq!(st, StatusCode::OK);

    let (st, _, _) = json_req(
        &app,
        "POST",
        "/v1/products",
        Some(json!({ "name": "BlockedByFinanceRole", "slug": format!("blocked-fin-{suffix}") })),
        Some(&fin_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // 5. Archived product blocks checkout quote; suspended builder blocks payouts
    sqlx::query("UPDATE projects SET status = 'ARCHIVED' WHERE id = $1")
        .bind(&app_id)
        .execute(&db)
        .await
        .unwrap();
    let (st, _, _) = json_req(
        &app,
        "GET",
        &format!("/v1/checkout/product/{app_id}"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let builder_id: Uuid = sqlx::query_scalar("SELECT builder_id FROM projects WHERE id = $1")
        .bind(&app_id)
        .fetch_one(&db)
        .await
        .unwrap();
    sqlx::query("UPDATE builders SET account_status = 'SUSPENDED' WHERE id = $1")
        .bind(builder_id)
        .execute(&db)
        .await
        .unwrap();
    let (st, _, _) = json_req(
        &app,
        "POST",
        "/v1/account/payouts",
        Some(json!({
            "amountCents": 100000,
            "destinationType": "bank_local",
            "destinationLabel": "BCA · 111 · Studio"
        })),
        Some(&owner_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // 6. SAML SP-initiated login endpoint
    let sso_domain = format!("corp-{suffix}.local");
    sqlx::query(
        "INSERT INTO saml_configs (builder_id, idp_entity_id, idp_sso_url, idp_certificate_pem, enabled, allowed_domains) VALUES ($1, $2, $3, 'CERT', TRUE, $4)",
    )
    .bind(builder_id)
    .bind("https://idp.example.com/entity")
    .bind("https://idp.example.com/sso")
    .bind(vec![sso_domain.clone()])
    .execute(&db)
    .await
    .unwrap();

    let (st, saml_cfg, _) = json_req(
        &app,
        "GET",
        "/v1/enterprise/saml/config",
        None,
        Some(&owner_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(saml_cfg["status"], "ACTIVE");

    let (st, saml_login, _) = json_req(
        &app,
        "GET",
        &format!("/v1/enterprise/saml/login?email=alice@{sso_domain}&format=json"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(saml_login["idpSsoUrl"], "https://idp.example.com/sso");
    assert!(saml_login["samlRequest"].as_str().unwrap().len() > 20);

    // 7. Custom domain TLS ask endpoint (/v1/domains/tls-verify)
    let custom_dom = format!("pay-{suffix}.vendor.local");
    let (st, _, _) = json_req(
        &app,
        "GET",
        &format!("/v1/domains/tls-verify?domain={custom_dom}"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    sqlx::query(
        "INSERT INTO custom_domains (id, builder_id, app_id, domain, verification_token, verified) VALUES ($1, $2, $3, $4, 'tok', TRUE)",
    )
    .bind(format!("dom_{suffix}"))
    .bind(builder_id)
    .bind(&app_id)
    .bind(&custom_dom)
    .execute(&db)
    .await
    .unwrap();

    let (st, tls_ok, _) = json_req(
        &app,
        "GET",
        &format!("/v1/domains/tls-verify?domain={custom_dom}"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(tls_ok["allowed"], true);
}

#[tokio::test]
async fn checkout_live_vs_test_mode_enforcement() {
    let suffix = &Uuid::new_v4().simple().to_string()[..8];
    let mut cfg = Config::from_env();
    cfg.sandbox_mode = false;
    cfg.admin_emails = vec![format!("adm_{suffix}@test.local")];

    let Ok(db) = PgPoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await
    else {
        eprintln!("Skipping Postgres integration test: DATABASE_URL unreachable");
        return;
    };
    sqlx::migrate!("./migrations").run(&db).await.unwrap();
    let auth = init_auth(&cfg).await.unwrap();
    let app = build_router(AppState::new(db.clone(), cfg, auth));

    let owner_email = format!("chk_owner_{suffix}@test.local");
    let owner_cookie = signup_user(&app, &db, &owner_email, "Checkout Owner", true).await;
    let (st, prod_res, _) = json_req(
        &app,
        "POST",
        "/v1/products",
        Some(json!({ "name": format!("LiveProd {suffix}"), "slug": format!("liveprod-{suffix}") })),
        Some(&owner_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let app_id = prod_res["id"].as_str().unwrap().to_string();
    sqlx::query("UPDATE projects SET use_managed_payment = TRUE WHERE id = $1")
        .bind(&app_id)
        .execute(&db)
        .await
        .unwrap();

    // 1. Live product + live server: anonymous viewer cannot trigger testMode
    let (st, meta_anon, _) = json_req(
        &app,
        "GET",
        &format!("/v1/checkout/product/{app_id}"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(meta_anon["productMode"], "live");
    assert_eq!(meta_anon["effectiveTestMode"], false);
    assert_eq!(meta_anon["canTestCheckout"], false);

    let (st, _, _) = json_req(
        &app,
        "POST",
        "/v1/checkout/session",
        Some(json!({
            "appId": app_id,
            "customerEmail": "attacker@evil.local",
            "testMode": true
        })),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);

    // 2. Owner session can run testMode on live product
    let (st, meta_owner, _) = json_req(
        &app,
        "GET",
        &format!("/v1/checkout/product/{app_id}"),
        None,
        Some(&owner_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(meta_owner["canTestCheckout"], true);

    let (st, owner_sess, _) = json_req(
        &app,
        "POST",
        "/v1/checkout/session",
        Some(json!({
            "appId": app_id,
            "customerEmail": "qa@owner.local",
            "testMode": true
        })),
        Some(&owner_cookie),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(owner_sess["mode"], "sandbox");

    // 3. Product switched to mode='test': /v1/checkout/product & /session default to test mode automatically
    sqlx::query("UPDATE projects SET mode = 'test' WHERE id = $1")
        .bind(&app_id)
        .execute(&db)
        .await
        .unwrap();

    let (st, meta_test_prod, _) = json_req(
        &app,
        "GET",
        &format!("/v1/checkout/product/{app_id}"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(meta_test_prod["productMode"], "test");
    assert_eq!(meta_test_prod["effectiveTestMode"], true);
    assert_eq!(meta_test_prod["canTestCheckout"], true);

    let (st, test_sess, _) = json_req(
        &app,
        "POST",
        "/v1/checkout/session",
        Some(json!({
            "appId": app_id,
            "customerEmail": "buyer@test.local"
        })),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(test_sess["mode"], "sandbox");
}
