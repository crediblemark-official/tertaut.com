use axum::{
    Json,
    extract::{Path, Query, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::CurrentSession;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id},
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEntitlementReq {
    pub key: String,
    pub name: String,
    pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertOfferingEntitlementReq {
    pub entitlement_id: String,
    pub quota_amount: Option<i64>,
    pub auto_issue_license: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListCustomersQuery {
    pub q: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertCustomerReq {
    pub email: String,
    pub external_user_id: Option<String>,
    pub name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantCustomerEntitlementReq {
    pub entitlement_id: String,
    pub source_type: Option<String>,
    pub source_id: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
}

pub async fn handle_list_entitlements(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    let rows = sqlx::query(
        "SELECT id, app_id, key, name, description, created_at FROM entitlements WHERE app_id = $1 ORDER BY created_at ASC",
    )
    .bind(&app_id)
    .fetch_all(&state.db)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "appId": r.get::<String, _>("app_id"),
                "key": r.get::<String, _>("key"),
                "name": r.get::<String, _>("name"),
                "description": r.get::<String, _>("description"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at"),
            })
        })
        .collect();

    Ok(Json(json!({ "entitlements": items })))
}

pub async fn handle_create_entitlement(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Json(req): Json<CreateEntitlementReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    let key = req.key.trim().to_ascii_lowercase().replace(' ', "_");
    if key.is_empty() {
        return Err(AppError::BadRequest("entitlement key wajib diisi".into()));
    }
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("nama entitlement wajib diisi".into()));
    }
    let id = format!("ent_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let desc = req.description.as_deref().unwrap_or("").trim();

    sqlx::query(
        r#"
        INSERT INTO entitlements (id, app_id, key, name, description)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (app_id, key) DO UPDATE
        SET name = EXCLUDED.name, description = EXCLUDED.description
        "#,
    )
    .bind(&id)
    .bind(&app_id)
    .bind(&key)
    .bind(name)
    .bind(desc)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "id": id,
        "appId": app_id,
        "key": key,
        "name": name,
        "description": desc,
    })))
}

pub async fn handle_delete_entitlement(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path((app_id, entitlement_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    sqlx::query("DELETE FROM offering_entitlements WHERE app_id = $1 AND entitlement_id = $2")
        .bind(&app_id)
        .bind(&entitlement_id)
        .execute(&state.db)
        .await?;

    sqlx::query("DELETE FROM customer_entitlements WHERE app_id = $1 AND entitlement_id = $2")
        .bind(&app_id)
        .bind(&entitlement_id)
        .execute(&state.db)
        .await?;

    sqlx::query("DELETE FROM entitlements WHERE app_id = $1 AND id = $2")
        .bind(&app_id)
        .bind(&entitlement_id)
        .execute(&state.db)
        .await?;

    Ok(Json(json!({ "deleted": true })))
}

pub async fn handle_list_offering_entitlements(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path((app_id, price_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    let rows = sqlx::query(
        r#"
        SELECT oe.id, oe.price_id, oe.entitlement_id, oe.quota_amount, oe.auto_issue_license,
               e.key AS entitlement_key, e.name AS entitlement_name
        FROM offering_entitlements oe
        JOIN entitlements e ON e.id = oe.entitlement_id
        WHERE oe.app_id = $1 AND oe.price_id = $2
        ORDER BY oe.created_at ASC
        "#,
    )
    .bind(&app_id)
    .bind(&price_id)
    .fetch_all(&state.db)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "priceId": r.get::<String, _>("price_id"),
                "entitlementId": r.get::<String, _>("entitlement_id"),
                "entitlementKey": r.get::<String, _>("entitlement_key"),
                "entitlementName": r.get::<String, _>("entitlement_name"),
                "quotaAmount": r.get::<Option<i64>, _>("quota_amount"),
                "autoIssueLicense": r.get::<bool, _>("auto_issue_license"),
            })
        })
        .collect();

    Ok(Json(json!({ "mappings": items })))
}

pub async fn handle_upsert_offering_entitlement(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path((app_id, price_id)): Path<(String, String)>,
    Json(req): Json<UpsertOfferingEntitlementReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    let id = format!("ofe_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let auto_issue = req.auto_issue_license.unwrap_or(true);

    sqlx::query(
        r#"
        INSERT INTO offering_entitlements (id, app_id, price_id, entitlement_id, quota_amount, auto_issue_license)
        VALUES ($1, $2, $3, $4, $5, $6)
        ON CONFLICT (price_id, entitlement_id) DO UPDATE
        SET quota_amount = EXCLUDED.quota_amount,
            auto_issue_license = EXCLUDED.auto_issue_license
        "#,
    )
    .bind(&id)
    .bind(&app_id)
    .bind(&price_id)
    .bind(req.entitlement_id.trim())
    .bind(req.quota_amount)
    .bind(auto_issue)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true, "priceId": price_id, "entitlementId": req.entitlement_id })))
}

pub async fn handle_delete_offering_entitlement(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path((app_id, price_id, entitlement_id)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    sqlx::query(
        "DELETE FROM offering_entitlements WHERE app_id = $1 AND price_id = $2 AND entitlement_id = $3",
    )
    .bind(&app_id)
    .bind(&price_id)
    .bind(&entitlement_id)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "deleted": true })))
}

pub async fn handle_list_customers(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Query(q): Query<ListCustomersQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    let search = q
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_ascii_lowercase()));

    let rows = sqlx::query(
        r#"
        SELECT c.id, c.email, c.external_user_id, c.name, c.created_at,
               (SELECT COUNT(*) FROM customer_entitlements ce WHERE ce.customer_id = c.id AND ce.status IN ('ACTIVE', 'GRACE_PERIOD')) AS active_entitlements,
               (SELECT COUNT(*) FROM licenses l WHERE l.app_id = c.app_id AND (l.customer_id = c.id OR LOWER(l.customer_email) = LOWER(c.email))) AS licenses_count
        FROM customers c
        WHERE c.app_id = $1
          AND ($2::TEXT IS NULL OR LOWER(c.email) LIKE $2 OR LOWER(COALESCE(c.external_user_id, '')) LIKE $2)
        ORDER BY c.created_at DESC
        LIMIT 200
        "#,
    )
    .bind(&app_id)
    .bind(search)
    .fetch_all(&state.db)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "email": r.get::<String, _>("email"),
                "externalUserId": r.get::<Option<String>, _>("external_user_id"),
                "name": r.get::<Option<String>, _>("name"),
                "activeEntitlements": r.get::<i64, _>("active_entitlements"),
                "licensesCount": r.get::<i64, _>("licenses_count"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at"),
            })
        })
        .collect();

    Ok(Json(json!({ "customers": items })))
}

pub async fn handle_upsert_customer(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Json(req): Json<UpsertCustomerReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    let email = req.email.trim().to_ascii_lowercase();
    if email.is_empty() || !email.contains('@') {
        return Err(AppError::BadRequest("email customer tidak valid".into()));
    }
    let id = format!("cus_{}", &Uuid::new_v4().simple().to_string()[..12]);

    let row = sqlx::query(
        r#"
        INSERT INTO customers (id, app_id, email, external_user_id, name)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (app_id, LOWER(email)) DO UPDATE
        SET external_user_id = COALESCE(EXCLUDED.external_user_id, customers.external_user_id),
            name = COALESCE(EXCLUDED.name, customers.name),
            updated_at = NOW()
        RETURNING id, email, external_user_id, name, created_at
        "#,
    )
    .bind(&id)
    .bind(&app_id)
    .bind(&email)
    .bind(req.external_user_id.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .bind(req.name.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({
        "id": row.get::<String, _>("id"),
        "email": row.get::<String, _>("email"),
        "externalUserId": row.get::<Option<String>, _>("external_user_id"),
        "name": row.get::<Option<String>, _>("name"),
        "createdAt": row.get::<DateTime<Utc>, _>("created_at"),
    })))
}

async fn build_customer_360(
    db: &sqlx::PgPool,
    app_id: &str,
    customer_row: sqlx::postgres::PgRow,
) -> Result<Value, AppError> {
    let cus_id: String = customer_row.get("id");
    let email: String = customer_row.get("email");
    let external_user_id: Option<String> = customer_row.get("external_user_id");
    let name: Option<String> = customer_row.get("name");

    let ent_rows = sqlx::query(
        r#"
        SELECT ce.id, ce.entitlement_id, e.key, e.name, ce.source_type, ce.source_id,
               ce.status, ce.expires_at, ce.grace_until
        FROM customer_entitlements ce
        JOIN entitlements e ON e.id = ce.entitlement_id
        WHERE ce.customer_id = $1
        ORDER BY ce.updated_at DESC
        "#,
    )
    .bind(&cus_id)
    .fetch_all(db)
    .await?;

    let entitlements: Vec<Value> = ent_rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "entitlementId": r.get::<String, _>("entitlement_id"),
                "key": r.get::<String, _>("key"),
                "name": r.get::<String, _>("name"),
                "sourceType": r.get::<String, _>("source_type"),
                "sourceId": r.get::<Option<String>, _>("source_id"),
                "status": r.get::<String, _>("status"),
                "expiresAt": r.get::<Option<DateTime<Utc>>, _>("expires_at"),
                "graceUntil": r.get::<Option<DateTime<Utc>>, _>("grace_until"),
            })
        })
        .collect();

    let lic_rows = sqlx::query(
        r#"
        SELECT l.id, l.license_key, l.status, l.license_type, l.max_seats, l.expires_at,
               (SELECT COUNT(*) FROM license_activations la WHERE la.license_id = l.id) AS used_seats
        FROM licenses l
        WHERE l.app_id = $1 AND (l.customer_id = $2 OR LOWER(l.customer_email) = LOWER($3))
        ORDER BY l.created_at DESC
        "#,
    )
    .bind(app_id)
    .bind(&cus_id)
    .bind(&email)
    .fetch_all(db)
    .await?;

    let licenses: Vec<Value> = lic_rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "licenseKey": r.get::<String, _>("license_key"),
                "status": r.get::<String, _>("status"),
                "licenseType": r.get::<String, _>("license_type"),
                "maxSeats": r.get::<i32, _>("max_seats"),
                "usedSeats": r.get::<i64, _>("used_seats"),
                "expiresAt": r.get::<Option<DateTime<Utc>>, _>("expires_at"),
            })
        })
        .collect();

    let wallet_balance: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(balance), 0)::BIGINT FROM credit_wallets WHERE app_id = $1 AND LOWER(customer_email) = LOWER($2)",
    )
    .bind(app_id)
    .bind(&email)
    .fetch_one(db)
    .await
    .unwrap_or(0);

    Ok(json!({
        "customer": {
            "id": cus_id,
            "appId": app_id,
            "email": email,
            "externalUserId": external_user_id,
            "name": name,
        },
        "entitlements": entitlements,
        "licenses": licenses,
        "creditBalance": wallet_balance,
    }))
}

pub async fn handle_get_customer_detail(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path((app_id, customer_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    let row = sqlx::query(
        "SELECT id, email, external_user_id, name FROM customers WHERE app_id = $1 AND id = $2 LIMIT 1",
    )
    .bind(&app_id)
    .bind(&customer_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("customer tidak ditemukan".into()))?;

    let data = build_customer_360(&state.db, &app_id, row).await?;
    Ok(Json(data))
}

pub async fn handle_grant_customer_entitlement(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path((app_id, customer_id)): Path<(String, String)>,
    Json(req): Json<GrantCustomerEntitlementReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    let id = format!("ce_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let src_type = req.source_type.as_deref().unwrap_or("manual");

    sqlx::query(
        r#"
        INSERT INTO customer_entitlements (id, app_id, customer_id, entitlement_id, source_type, source_id, status, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6, 'ACTIVE', $7)
        ON CONFLICT (customer_id, entitlement_id) DO UPDATE
        SET status = 'ACTIVE',
            source_type = EXCLUDED.source_type,
            source_id = EXCLUDED.source_id,
            expires_at = EXCLUDED.expires_at,
            updated_at = NOW()
        "#,
    )
    .bind(&id)
    .bind(&app_id)
    .bind(&customer_id)
    .bind(req.entitlement_id.trim())
    .bind(src_type)
    .bind(req.source_id.as_deref())
    .bind(req.expires_at)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true, "customerId": customer_id, "entitlementId": req.entitlement_id })))
}

pub async fn handle_revoke_customer_entitlement(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path((app_id, customer_id, entitlement_id)): Path<(String, String, String)>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;

    sqlx::query(
        "UPDATE customer_entitlements SET status = 'REVOKED', updated_at = NOW() WHERE app_id = $1 AND customer_id = $2 AND entitlement_id = $3",
    )
    .bind(&app_id)
    .bind(&customer_id)
    .bind(&entitlement_id)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "revoked": true })))
}

pub async fn handle_get_customer_entitlements_sdk(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(email_or_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let api_key = headers
        .get("x-tertaut-api-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("header x-tertaut-api-key wajib diisi".into()))?;

    let app_id: String = sqlx::query_scalar(
        "SELECT id FROM projects WHERE api_key = $1 OR test_api_key = $1 LIMIT 1",
    )
    .bind(api_key)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("API key produk tidak valid".into()))?;

    let target = email_or_id.trim();
    let row = sqlx::query(
        r#"
        SELECT id, email, external_user_id, name
        FROM customers
        WHERE app_id = $1 AND (LOWER(email) = LOWER($2) OR external_user_id = $2 OR id = $2)
        LIMIT 1
        "#,
    )
    .bind(&app_id)
    .bind(target)
    .fetch_optional(&state.db)
    .await?;

    let Some(cus_row) = row else {
        return Ok(Json(json!({
            "customer": { "email": target, "appId": app_id },
            "entitlements": [],
            "licenses": [],
            "creditBalance": 0,
        })));
    };

    let data = build_customer_360(&state.db, &app_id, cus_row).await?;
    Ok(Json(data))
}

pub async fn sync_entitlements_from_webhook(
    db: &sqlx::PgPool,
    app_id: &str,
    email: &str,
    license_key: Option<&str>,
    price_id: Option<&str>,
    event_id: &str,
    action: &str,
) -> Result<(), AppError> {
    let clean_email = email.trim().to_ascii_lowercase();
    if clean_email.is_empty() || !clean_email.contains('@') {
        return Ok(());
    }

    let cus_id = format!("cus_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let resolved_cus_id: String = sqlx::query_scalar(
        r#"
        INSERT INTO customers (id, app_id, email)
        VALUES ($1, $2, $3)
        ON CONFLICT (app_id, LOWER(email)) DO UPDATE
        SET updated_at = NOW()
        RETURNING id
        "#,
    )
    .bind(&cus_id)
    .bind(app_id)
    .bind(&clean_email)
    .fetch_one(db)
    .await?;

    if action == "issued" {
        if let Some(key) = license_key {
            sqlx::query(
                "UPDATE licenses SET customer_id = $1, updated_at = NOW() WHERE app_id = $2 AND license_key = $3",
            )
            .bind(&resolved_cus_id)
            .bind(app_id)
            .bind(key)
            .execute(db)
            .await?;
        }

        let ent_ids: Vec<String> = if let Some(pid) = price_id.filter(|s| !s.trim().is_empty()) {
            sqlx::query_scalar(
                "SELECT entitlement_id FROM offering_entitlements WHERE app_id = $1 AND price_id = $2",
            )
            .bind(app_id)
            .bind(pid.trim())
            .fetch_all(db)
            .await?
        } else {
            Vec::new()
        };

        for ent_id in ent_ids {
            let ce_id = format!("ce_{}", &Uuid::new_v4().simple().to_string()[..12]);
            sqlx::query(
                r#"
                INSERT INTO customer_entitlements (id, app_id, customer_id, entitlement_id, source_type, source_id, status)
                VALUES ($1, $2, $3, $4, 'webhook', $5, 'ACTIVE')
                ON CONFLICT (customer_id, entitlement_id) DO UPDATE
                SET status = 'ACTIVE',
                    source_type = 'webhook',
                    source_id = EXCLUDED.source_id,
                    updated_at = NOW()
                "#,
            )
            .bind(&ce_id)
            .bind(app_id)
            .bind(&resolved_cus_id)
            .bind(&ent_id)
            .bind(event_id)
            .execute(db)
            .await?;
        }
    } else if action == "revoked" {
        sqlx::query(
            "UPDATE customer_entitlements SET status = 'REVOKED', updated_at = NOW() WHERE app_id = $1 AND customer_id = $2",
        )
        .bind(app_id)
        .bind(&resolved_cus_id)
        .execute(db)
        .await?;
    }

    Ok(())
}

