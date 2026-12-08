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

#[tokio::test]
async fn admin_panel_rbac_payouts_and_builder_plan_override() {
    let admin_email = format!("admin_{}@test.local", &Uuid::new_v4().simple().to_string()[..8]);
    let Some((app, db)) = setup_app_with_admin(&admin_email).await else {
        eprintln!("Skipping Postgres integration test: DATABASE_URL unreachable");
        return;
    };

    // 1. Sign up non-admin user & verify non-admin is denied
    let user_email = format!("user_{}@test.local", &Uuid::new_v4().simple().to_string()[..8]);
    let (u_st, _, user_cookie) = json_req(
        &app,
        "POST",
        "/api/auth/sign-up/email",
        Some(json!({ "email": user_email, "password": "TestPassword123!", "name": "Regular User" })),
        None,
    )
    .await;
    assert_eq!(u_st, StatusCode::OK);

    let (me_user_st, me_user_val, _) =
        json_req(&app, "GET", "/v1/admin/me", None, Some(&user_cookie)).await;
    assert_eq!(me_user_st, StatusCode::OK);
    assert_eq!(me_user_val["isAdmin"], false);

    let (ov_deny_st, _, _) =
        json_req(&app, "GET", "/v1/admin/overview", None, Some(&user_cookie)).await;
    assert_eq!(ov_deny_st, StatusCode::FORBIDDEN);

    // 2. Sign up admin user (initially unverified -> must be denied!)
    let (a_st, _, admin_cookie) = json_req(
        &app,
        "POST",
        "/api/auth/sign-up/email",
        Some(json!({ "email": admin_email, "password": "AdminPassword123!", "name": "Super Admin" })),
        None,
    )
    .await;
    assert_eq!(a_st, StatusCode::OK);

    let (ov_unverified_st, _, _) =
        json_req(&app, "GET", "/v1/admin/overview", None, Some(&admin_cookie)).await;
    assert_eq!(ov_unverified_st, StatusCode::FORBIDDEN);

    // Mark admin email verified
    sqlx::query(r#"UPDATE "user" SET email_verified = true WHERE email = $1"#)
        .bind(&admin_email)
        .execute(&db)
        .await
        .unwrap();

    let (me_admin_st, me_admin_val, _) =
        json_req(&app, "GET", "/v1/admin/me", None, Some(&admin_cookie)).await;
    assert_eq!(me_admin_st, StatusCode::OK);
    assert_eq!(me_admin_val["isAdmin"], true);

    // 3. Seed a test builder & 2 PENDING payout requests
    let builder_id = Uuid::new_v4();
    let builder_email = format!("bld_{}@test.local", &Uuid::new_v4().simple().to_string()[..8]);
    sqlx::query("INSERT INTO builders (id, api_key, email, name) VALUES ($1, $2, $3, 'Test Vendor')")
        .bind(builder_id)
        .bind(format!("bld_{}", Uuid::new_v4().simple()))
        .bind(&builder_email)
        .execute(&db)
        .await
        .unwrap();

    let payout_disburse_id = Uuid::new_v4();
    let payout_reject_id = Uuid::new_v4();
    for pid in [payout_disburse_id, payout_reject_id] {
        sqlx::query(
            "INSERT INTO payout_requests (id, user_id, destination_type, destination_label, amount_cents, currency, status) VALUES ($1, $2, 'bank_local', 'BCA · 123456 · Vendor', 150000, 'IDR', 'PENDING')",
        )
        .bind(pid)
        .bind(builder_id.to_string())
        .execute(&db)
        .await
        .unwrap();
    }

    // 4. Admin overview, payouts, and disburse/reject
    let (ov_ok_st, ov_val, _) =
        json_req(&app, "GET", "/v1/admin/overview", None, Some(&admin_cookie)).await;
    assert_eq!(ov_ok_st, StatusCode::OK);
    assert!(ov_val["buildersCount"].as_i64().unwrap_or(0) >= 1);

    let (disb_st, disb_val, _) = json_req(
        &app,
        "POST",
        &format!("/v1/admin/payouts/{payout_disburse_id}/disburse"),
        Some(json!({})),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(disb_st, StatusCode::OK, "disburse: {disb_val}");
    assert_eq!(disb_val["status"], "PAID");

    let (rej_st, rej_val, _) = json_req(
        &app,
        "POST",
        &format!("/v1/admin/payouts/{payout_reject_id}/reject"),
        Some(json!({ "reason": "Rekening tidak valid" })),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(rej_st, StatusCode::OK, "reject: {rej_val}");
    assert_eq!(rej_val["status"], "REJECTED");

    // 5. Admin overrides builder plan_tier -> scale
    let (plan_st, plan_val, _) = json_req(
        &app,
        "PATCH",
        &format!("/v1/admin/builders/{builder_id}/plan"),
        Some(json!({ "planTier": "scale" })),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(plan_st, StatusCode::OK, "plan override: {plan_val}");
    assert_eq!(plan_val["planTier"], "scale");

    // Cleanup
    let _ = sqlx::query("DELETE FROM payout_requests WHERE id = ANY($1)")
        .bind(vec![payout_disburse_id, payout_reject_id])
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM vendor_subscriptions WHERE user_id = $1")
        .bind(builder_id.to_string())
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM builders WHERE id = $1")
        .bind(builder_id)
        .execute(&db)
        .await;
    let _ = sqlx::query(r#"DELETE FROM "user" WHERE email IN ($1, $2)"#)
        .bind(&user_email)
        .bind(&admin_email)
        .execute(&db)
        .await;
}
