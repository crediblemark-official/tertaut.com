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
async fn standalone_managed_payment_flow_without_projects_or_licenses() {
    let Some((app, db)) = setup_app().await else {
        eprintln!("skipping managed_payment_integration: postgres unavailable");
        return;
    };

    let builder_id = Uuid::new_v4();
    let acct_id = format!("mpa_{}", &builder_id.simple().to_string()[..12]);
    let test_key = format!("mp_test_{}", builder_id.simple());
    let live_key = format!("mp_live_{}", builder_id.simple());
    let wh_secret = format!("whsec_{}", builder_id.simple());

    sqlx::query(
        r#"
        INSERT INTO managed_payment_accounts
            (id, builder_id, live_api_key, test_api_key, mode, webhook_secret)
        VALUES ($1, $2, $3, $4, 'sandbox', $5)
        "#,
    )
    .bind(&acct_id)
    .bind(builder_id)
    .bind(&live_key)
    .bind(&test_key)
    .bind(&wh_secret)
    .execute(&db)
    .await
    .expect("insert managed_payment_accounts");

    let order_id = format!("ORD-{}", &Uuid::new_v4().simple().to_string()[..8]);

    let (status, created) = call(
        &app,
        "POST",
        "/v1/payments",
        Some(json!({
            "order_id": order_id,
            "amount": 50000,
            "currency": "IDR",
            "expires_in_hours": 12,
            "description": "Standalone Invoice Test",
        })),
        &[("x-api-key", &test_key)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "create payment failed: {created}");
    assert_eq!(created["status"], "pending");
    assert_eq!(created["amount"], 50000);
    assert!(created["fee"].as_i64().unwrap() > 0);
    assert!(
        created["payment_link_url"]
            .as_str()
            .unwrap()
            .contains("/pay-link/?id=")
    );

    let payment_id = created["payment_id"].as_str().unwrap().to_string();

    let (pub_status, pub_res) = call(
        &app,
        "GET",
        &format!("/v1/managed-payment/public/{payment_id}"),
        None,
        &[],
    )
    .await;
    assert_eq!(pub_status, StatusCode::OK);
    assert_eq!(pub_res["status"], "pending");

    let (sim_status, sim_res) = call(
        &app,
        "POST",
        &format!("/v1/payments/{payment_id}/simulate"),
        Some(json!({ "outcome": "paid" })),
        &[("x-api-key", &test_key)],
    )
    .await;
    assert_eq!(sim_status, StatusCode::OK, "simulate failed: {sim_res}");
    assert_eq!(sim_res["status"], "paid");

    let (get_status, fetched) = call(
        &app,
        "GET",
        &format!("/v1/payments/{payment_id}"),
        None,
        &[("x-api-key", &test_key)],
    )
    .await;
    assert_eq!(get_status, StatusCode::OK);
    assert_eq!(fetched["status"], "paid");

    let _ = sqlx::query("DELETE FROM managed_payments WHERE builder_id = $1")
        .bind(builder_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM managed_payment_accounts WHERE id = $1")
        .bind(&acct_id)
        .execute(&db)
        .await;
}
