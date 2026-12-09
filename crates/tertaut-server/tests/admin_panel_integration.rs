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
    let admin_email = format!(
        "admin_{}@test.local",
        &Uuid::new_v4().simple().to_string()[..8]
    );
    let Some((app, db)) = setup_app_with_admin(&admin_email).await else {
        eprintln!("Skipping Postgres integration test: DATABASE_URL unreachable");
        return;
    };

    // 1. Sign up non-admin user & verify non-admin is denied
    let user_email = format!(
        "user_{}@test.local",
        &Uuid::new_v4().simple().to_string()[..8]
    );
    let (u_st, _, user_cookie) = json_req(
        &app,
        "POST",
        "/api/auth/sign-up/email",
        Some(
            json!({ "email": user_email, "password": "TestPassword123!", "name": "Regular User" }),
        ),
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
        Some(
            json!({ "email": admin_email, "password": "AdminPassword123!", "name": "Super Admin" }),
        ),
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
    let builder_email = format!(
        "bld_{}@test.local",
        &Uuid::new_v4().simple().to_string()[..8]
    );
    sqlx::query(
        "INSERT INTO builders (id, api_key, email, name) VALUES ($1, $2, $3, 'Test Vendor')",
    )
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

    // 6. Admin moderates builder account_status (no-KYC trust controls)
    let (mod_st, mod_val, _) = json_req(
        &app,
        "PATCH",
        &format!("/v1/admin/builders/{builder_id}/moderation"),
        Some(json!({ "accountStatus": "UNDER_REVIEW", "reason": "Lonjakan transaksi" })),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(mod_st, StatusCode::OK, "moderate builder: {mod_val}");
    assert_eq!(mod_val["accountStatus"], "UNDER_REVIEW");

    let (mod_ok_st, mod_ok_val, _) = json_req(
        &app,
        "PATCH",
        &format!("/v1/admin/builders/{builder_id}/moderation"),
        Some(json!({ "accountStatus": "ACTIVE" })),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(mod_ok_st, StatusCode::OK, "restore builder: {mod_ok_val}");
    assert_eq!(mod_ok_val["accountStatus"], "ACTIVE");

    // 7. Admin reads & updates global platform settings
    let (set_get_st, set_get_val, _) =
        json_req(&app, "GET", "/v1/admin/settings", None, Some(&admin_cookie)).await;
    assert_eq!(set_get_st, StatusCode::OK, "get settings: {set_get_val}");

    let (set_upd_st, set_upd_val, _) = json_req(
        &app,
        "PATCH",
        "/v1/admin/settings",
        Some(json!({ "morFeeBps": 450, "minPayoutIdr": 75000, "autoHoldFlaggedPayout": false })),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(set_upd_st, StatusCode::OK, "update settings: {set_upd_val}");
    assert_eq!(set_upd_val["settings"]["morFeeBps"], 450);
    assert_eq!(set_upd_val["settings"]["minPayoutIdr"], 75000);
    assert_eq!(set_upd_val["settings"]["autoHoldFlaggedPayout"], false);

    // 8. Admin lists transactions & refunds one -> revokes linked license
    let test_app_id = format!("app_adm_{}", &Uuid::new_v4().simple().to_string()[..8]);
    let test_lic_id = format!("lic_adm_{}", &Uuid::new_v4().simple().to_string()[..8]);
    let test_lic_key = format!(
        "TT-ADM-{}",
        Uuid::new_v4().simple().to_string()[..8].to_uppercase()
    );
    let test_ledger_id = Uuid::new_v4();

    sqlx::query("INSERT INTO projects (id, api_key, builder_id, name, slug) VALUES ($1, $2, $3, 'Admin Test App', $4)")
        .bind(&test_app_id)
        .bind(format!("tt_live_{}", Uuid::new_v4().simple()))
        .bind(builder_id)
        .bind(&test_app_id)
        .execute(&db)
        .await
        .unwrap();

    sqlx::query("INSERT INTO licenses (id, app_id, mode, license_key, customer_email, status, max_seats, license_type) VALUES ($1, $2, 'live', $3, 'buyer@contoh.id', 'ACTIVE', 1, 'node_locked')")
        .bind(&test_lic_id)
        .bind(&test_app_id)
        .bind(&test_lic_key)
        .execute(&db)
        .await
        .unwrap();

    sqlx::query(
        r#"
        INSERT INTO billing_ledger_entries
            (id, app_id, provider, track, event_type, customer_email, gross_amount_cents, fee_cents, net_amount_cents, currency, license_key)
        VALUES ($1, $2, 'mayar', 'managed_mor', 'payment.settled', 'buyer@contoh.id', 299000, 14950, 284050, 'IDR', $3)
        "#,
    )
    .bind(test_ledger_id)
    .bind(&test_app_id)
    .bind(&test_lic_key)
    .execute(&db)
    .await
    .unwrap();

    let (tx_list_st, tx_list_val, _) = json_req(
        &app,
        "GET",
        "/v1/admin/transactions",
        None,
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(tx_list_st, StatusCode::OK, "list tx: {tx_list_val}");
    assert!(
        tx_list_val["transactions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["id"] == test_ledger_id.to_string())
    );

    let (ref_st, ref_val, _) = json_req(
        &app,
        "POST",
        &format!("/v1/admin/transactions/{test_ledger_id}/refund"),
        Some(json!({ "reason": "Permintaan refund pembeli" })),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(ref_st, StatusCode::OK, "refund tx: {ref_val}");
    assert_eq!(ref_val["revokedLicenses"], 1);

    let lic_status: String = sqlx::query_scalar("SELECT status FROM licenses WHERE id = $1")
        .bind(&test_lic_id)
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(lic_status, "REVOKED");

    // 9. Admin extended: transaction period filter, per-product moderation, webhook retry, platform coupons
    let (tx_days_st, _, _) = json_req(
        &app,
        "GET",
        "/v1/admin/transactions?days=30",
        None,
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(tx_days_st, StatusCode::OK);

    let (prod_list_st, prod_list_val, _) =
        json_req(&app, "GET", "/v1/admin/products", None, Some(&admin_cookie)).await;
    assert_eq!(
        prod_list_st,
        StatusCode::OK,
        "list products: {prod_list_val}"
    );
    assert!(
        prod_list_val["products"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["id"] == test_app_id)
    );

    let (prod_mod_st, prod_mod_val, _) = json_req(
        &app,
        "PATCH",
        &format!("/v1/admin/products/{test_app_id}/moderation"),
        Some(json!({ "status": "SUSPENDED", "reason": "Pelanggaran ToS" })),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(
        prod_mod_st,
        StatusCode::OK,
        "suspend product: {prod_mod_val}"
    );
    assert_eq!(prod_mod_val["status"], "SUSPENDED");

    let test_wh_id = Uuid::new_v4();
    let test_deliv_id = Uuid::new_v4();
    sqlx::query("INSERT INTO outbound_webhooks (id, app_id, target_url, event_filter, secret, enabled) VALUES ($1, $2, 'https://example.com/hook', '*', 'whsec_test', true)")
        .bind(test_wh_id)
        .bind(&test_app_id)
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("INSERT INTO outbound_webhook_deliveries (id, webhook_id, app_id, event_type, payload, status, attempts, last_error) VALUES ($1, $2, $3, 'license.issued', '{}'::jsonb, 'FAILED', 3, 'timeout')")
        .bind(test_deliv_id)
        .bind(test_wh_id)
        .bind(&test_app_id)
        .execute(&db)
        .await
        .unwrap();

    let (wh_list_st, wh_list_val, _) = json_req(
        &app,
        "GET",
        "/v1/admin/webhooks?status=FAILED",
        None,
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(wh_list_st, StatusCode::OK, "list webhooks: {wh_list_val}");
    assert!(
        wh_list_val["deliveries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["id"] == test_deliv_id.to_string())
    );

    let (wh_retry_st, wh_retry_val, _) = json_req(
        &app,
        "POST",
        &format!("/v1/admin/webhooks/{test_deliv_id}/retry"),
        Some(json!({})),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(wh_retry_st, StatusCode::OK, "retry webhook: {wh_retry_val}");
    assert_eq!(wh_retry_val["status"], "PENDING");

    let cpn_code = format!(
        "ADM{}",
        Uuid::new_v4().simple().to_string()[..6].to_uppercase()
    );
    let (cpn_cr_st, cpn_cr_val, _) = json_req(
        &app,
        "POST",
        "/v1/admin/coupons",
        Some(json!({ "code": cpn_code, "discountType": "percent", "discountValue": 25 })),
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(cpn_cr_st, StatusCode::OK, "create coupon: {cpn_cr_val}");
    let cpn_id = cpn_cr_val["id"].as_str().unwrap().to_string();

    let (cpn_del_st, _, _) = json_req(
        &app,
        "DELETE",
        &format!("/v1/admin/coupons/{cpn_id}"),
        None,
        Some(&admin_cookie),
    )
    .await;
    assert_eq!(cpn_del_st, StatusCode::OK);

    // Cleanup
    let _ = sqlx::query("DELETE FROM outbound_webhook_deliveries WHERE id = $1")
        .bind(test_deliv_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM outbound_webhooks WHERE id = $1")
        .bind(test_wh_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM billing_ledger_entries WHERE id = $1")
        .bind(test_ledger_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM licenses WHERE id = $1")
        .bind(&test_lic_id)
        .execute(&db)
        .await;
    let _ = sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(&test_app_id)
        .execute(&db)
        .await;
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
