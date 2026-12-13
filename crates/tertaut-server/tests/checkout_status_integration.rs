use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use tertaut_server::{auth::init_auth, config::Config, routes::build_router, state::AppState};
use tower::ServiceExt;
use uuid::Uuid;

async fn setup_app() -> Option<(axum::Router, sqlx::PgPool)> {
    let mut cfg = Config::from_env();
    cfg.sandbox_mode = false;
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

async fn call(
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
    let req = match body {
        Some(b) => builder
            .header("content-type", "application/json")
            .body(Body::from(b.to_string()))
            .unwrap(),
        None => builder.body(Body::empty()).unwrap(),
    };
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({})),
    )
}

#[tokio::test]
async fn checkout_status_goes_from_pending_to_paid_with_license_key() {
    let Some((app, db)) = setup_app().await else {
        eprintln!("Skipping Postgres integration test: DATABASE_URL unreachable");
        return;
    };

    let suffix = Uuid::new_v4().simple().to_string();
    let app_id = format!("app_cs_{}", &suffix[..10]);
    let test_key = format!("tt_test_{suffix}");
    let email = format!("buyer-{}@example.com", &suffix[..8]);

    let builder_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO builders (id, api_key, email, name) VALUES ($1, $2, $3, 'CS Builder')",
    )
    .bind(builder_id)
    .bind(format!("bk_{suffix}"))
    .bind(format!("cs-{}@example.com", &suffix[..10]))
    .execute(&db)
    .await
    .expect("insert builder");

    sqlx::query(
        "INSERT INTO projects (id, api_key, test_api_key, builder_id, name, slug, mode, app_type, use_managed_payment) \
         VALUES ($1, $2, $3, $4, 'Checkout Status App', $5, 'test', 'desktop_onprem', TRUE)",
    )
    .bind(&app_id)
    .bind(format!("tt_live_{suffix}"))
    .bind(&test_key)
    .bind(builder_id)
    .bind(format!("cs-{}", &suffix[..10]))
    .execute(&db)
    .await
    .expect("insert project");

    let auth = [("x-tertaut-api-key", test_key.as_str())];

    let (status, session) = call(
        &app,
        "POST",
        "/v1/checkout/session",
        Some(json!({ "appId": app_id, "customerEmail": email, "testMode": true })),
        &auth,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "session: {session}");
    let tx = session["transactionId"].as_str().expect("transactionId");
    let ticket = session["ticket"].as_str().expect("ticket");

    let status_uri = format!("/v1/checkout/status/{tx}");

    let (s, _) = call(&app, "GET", &status_uri, None, &[]).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED, "missing ticket");
    let (s, _) = call(
        &app,
        "GET",
        &format!("{status_uri}?ticket=1.deadbeef"),
        None,
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED, "forged ticket");

    let (s, pending) = call(
        &app,
        "GET",
        &format!("{status_uri}?ticket={ticket}"),
        None,
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::OK, "pending: {pending}");
    assert_eq!(pending["paymentStatus"], "PENDING");
    assert!(pending["licenseKey"].is_null());
    assert_eq!(pending["mode"], "sandbox");

    let (s, done) = call(
        &app,
        "POST",
        "/v1/checkout/complete",
        Some(json!({ "appId": app_id, "customerEmail": email, "testMode": true })),
        &auth,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "complete: {done}");
    let license_key = done["licenseKey"].as_str().expect("licenseKey").to_string();

    let (s, paid) = call(
        &app,
        "GET",
        &format!("{status_uri}?ticket={ticket}"),
        None,
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::OK, "paid: {paid}");
    assert_eq!(paid["paymentStatus"], "PAID");
    assert_eq!(paid["licenseKey"], license_key.as_str());
    assert!(paid["paidAt"].is_string());

    // Hosted /pay/?test=1 flow: complete with (transactionId, ticket) without x-tertaut-api-key.
    let (s, s2) = call(
        &app,
        "POST",
        "/v1/checkout/session",
        Some(json!({ "appId": app_id, "customerEmail": email, "testMode": true })),
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::OK, "create session 2: {s2}");
    let tx2 = s2["transactionId"].as_str().expect("tx2");
    let ticket2 = s2["ticket"].as_str().expect("ticket2");

    let (s, done2) = call(
        &app,
        "POST",
        "/v1/checkout/complete",
        Some(json!({
            "appId": app_id,
            "customerEmail": email,
            "testMode": true,
            "transactionId": tx2,
            "ticket": ticket2
        })),
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::OK, "complete via ticket: {done2}");
    assert!(done2["licenseKey"].is_string());

    // Replaying the same (transactionId, ticket) must be rejected.
    let (s, _) = call(
        &app,
        "POST",
        "/v1/checkout/complete",
        Some(json!({
            "appId": app_id,
            "customerEmail": email,
            "testMode": true,
            "transactionId": tx2,
            "ticket": ticket2
        })),
        &[],
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "replay ticket must be rejected");

    let _ = sqlx::query("DELETE FROM checkout_sessions WHERE app_id = $1")
        .bind(&app_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM licenses WHERE app_id = $1")
        .bind(&app_id)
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
