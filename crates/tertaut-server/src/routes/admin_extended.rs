use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{delete, get, patch, post},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::admin::assert_admin;
use crate::{
    auth::AppAuthSchema, error::AppError, services::audit::record_audit_log, state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModerateProductReq {
    pub status: String,
    pub reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListWebhooksQuery {
    pub status: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePlatformCouponReq {
    pub code: String,
    pub discount_type: Option<String>,
    pub discount_value: i64,
    pub max_redemptions: Option<i32>,
}

async fn handle_admin_list_products(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
) -> Result<Json<Value>, AppError> {
    assert_admin(&state, &session)?;
    let rows = sqlx::query(
        r#"
        SELECT
            p.id, p.name, p.slug, p.mode, p.product_mode, p.billing_track,
            p.status, p.suspended_reason, p.created_at,
            b.email AS builder_email,
            COUNT(DISTINCT l.id) AS licenses_count
        FROM projects p
        JOIN builders b ON b.id = p.builder_id
        LEFT JOIN licenses l ON l.app_id = p.id
        GROUP BY p.id, p.name, p.slug, p.mode, p.product_mode, p.billing_track,
                 p.status, p.suspended_reason, p.created_at, b.email
        ORDER BY p.created_at DESC
        LIMIT 100
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    let products: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "name": r.get::<String, _>("name"),
                "slug": r.get::<String, _>("slug"),
                "mode": r.get::<String, _>("mode"),
                "productMode": r.get::<String, _>("product_mode"),
                "billingTrack": r.get::<String, _>("billing_track"),
                "status": r.get::<String, _>("status"),
                "suspendedReason": r.get::<Option<String>, _>("suspended_reason"),
                "builderEmail": r.get::<String, _>("builder_email"),
                "licensesCount": r.get::<i64, _>("licenses_count"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "products": products })))
}

async fn handle_admin_moderate_product(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Path(app_id): Path<String>,
    Json(req): Json<ModerateProductReq>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;
    let status = req.status.trim().to_ascii_uppercase();
    if !matches!(status.as_str(), "ACTIVE" | "SUSPENDED") {
        return Err(AppError::BadRequest(
            "status produk harus ACTIVE atau SUSPENDED".into(),
        ));
    }
    let reason = if status == "ACTIVE" {
        None
    } else {
        req.reason
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
    };

    let clean_id = app_id.trim();
    let updated_name: Option<String> = sqlx::query_scalar(
        "UPDATE projects SET status = $2, suspended_reason = $3 WHERE id = $1 RETURNING name",
    )
    .bind(clean_id)
    .bind(&status)
    .bind(reason.as_deref())
    .fetch_optional(&state.db)
    .await?;

    let Some(name) = updated_name else {
        return Err(AppError::NotFound("produk tidak ditemukan".into()));
    };

    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        Some(clean_id),
        "admin.product.moderation",
        "project",
        clean_id,
        json!({ "name": name, "status": status, "reason": reason }),
    )
    .await?;

    Ok(Json(json!({
        "ok": true,
        "appId": clean_id,
        "status": status,
        "reason": reason,
    })))
}

async fn handle_admin_list_webhooks(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Query(query): Query<ListWebhooksQuery>,
) -> Result<Json<Value>, AppError> {
    assert_admin(&state, &session)?;
    let status = query
        .status
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("ALL"))
        .map(str::to_ascii_uppercase);

    let rows = sqlx::query(
        r#"
        SELECT
            d.id, d.webhook_id, d.app_id, COALESCE(p.name, d.app_id) AS product_name,
            w.target_url, d.event_type, d.status, d.attempts,
            d.response_code, d.last_error, d.created_at
        FROM outbound_webhook_deliveries d
        JOIN outbound_webhooks w ON w.id = d.webhook_id
        LEFT JOIN projects p ON p.id = d.app_id
        WHERE ($1::TEXT IS NULL OR UPPER(d.status) = $1)
        ORDER BY d.created_at DESC
        LIMIT 100
        "#,
    )
    .bind(status.as_deref())
    .fetch_all(&state.db)
    .await?;

    let deliveries: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "webhookId": r.get::<Uuid, _>("webhook_id").to_string(),
                "appId": r.get::<String, _>("app_id"),
                "productName": r.get::<String, _>("product_name"),
                "targetUrl": r.get::<String, _>("target_url"),
                "eventType": r.get::<String, _>("event_type"),
                "status": r.get::<String, _>("status"),
                "attempts": r.get::<i32, _>("attempts"),
                "responseCode": r.get::<Option<i32>, _>("response_code"),
                "lastError": r.get::<Option<String>, _>("last_error"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "deliveries": deliveries })))
}

async fn handle_admin_retry_webhook(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Path(delivery_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;
    let app_id: Option<String> = sqlx::query_scalar(
        "UPDATE outbound_webhook_deliveries SET status = 'PENDING' WHERE id = $1 RETURNING app_id",
    )
    .bind(delivery_id)
    .fetch_optional(&state.db)
    .await?;

    let Some(app_id) = app_id else {
        return Err(AppError::NotFound(
            "delivery webhook tidak ditemukan".into(),
        ));
    };

    let deliv_str = delivery_id.to_string();
    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        Some(&app_id),
        "admin.webhook.retry",
        "webhook_delivery",
        &deliv_str,
        json!({ "deliveryId": deliv_str }),
    )
    .await?;

    Ok(Json(
        json!({ "ok": true, "deliveryId": deliv_str, "status": "PENDING" }),
    ))
}

async fn handle_admin_list_coupons(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
) -> Result<Json<Value>, AppError> {
    assert_admin(&state, &session)?;
    let rows = sqlx::query(
        "SELECT id, code, discount_type, discount_value, max_redemptions, redeemed_count, active, created_at FROM platform_coupons ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(&state.db)
    .await?;

    let coupons: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "code": r.get::<String, _>("code"),
                "discountType": r.get::<String, _>("discount_type"),
                "discountValue": r.get::<i64, _>("discount_value"),
                "maxRedemptions": r.get::<Option<i32>, _>("max_redemptions"),
                "redeemedCount": r.get::<i32, _>("redeemed_count"),
                "active": r.get::<bool, _>("active"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "coupons": coupons })))
}

async fn handle_admin_create_coupon(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Json(req): Json<CreatePlatformCouponReq>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;
    let code = req.code.trim().to_ascii_uppercase();
    if code.is_empty() || code.len() > 32 {
        return Err(AppError::BadRequest(
            "kode kupon wajib 1-32 karakter".into(),
        ));
    }
    let dtype = req
        .discount_type
        .as_deref()
        .unwrap_or("percent")
        .trim()
        .to_ascii_lowercase();
    if !matches!(dtype.as_str(), "percent" | "fixed") {
        return Err(AppError::BadRequest(
            "discountType harus percent atau fixed".into(),
        ));
    }
    if req.discount_value <= 0 || (dtype == "percent" && req.discount_value > 100) {
        return Err(AppError::BadRequest("nilai diskon tidak valid".into()));
    }

    let id = format!("pcpn_{}", &Uuid::new_v4().simple().to_string()[..12]);
    sqlx::query(
        "INSERT INTO platform_coupons (id, code, discount_type, discount_value, max_redemptions) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(&id)
    .bind(&code)
    .bind(&dtype)
    .bind(req.discount_value)
    .bind(req.max_redemptions.filter(|&m| m > 0))
    .execute(&state.db)
    .await?;

    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        None,
        "admin.coupon.create",
        "platform_coupon",
        &id,
        json!({ "code": code, "discountType": dtype, "discountValue": req.discount_value }),
    )
    .await?;

    Ok(Json(json!({ "ok": true, "id": id, "code": code })))
}

async fn handle_admin_delete_coupon(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Path(coupon_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;
    let clean_id = coupon_id.trim();
    let res = sqlx::query("DELETE FROM platform_coupons WHERE id = $1")
        .bind(clean_id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("kupon platform tidak ditemukan".into()));
    }
    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        None,
        "admin.coupon.delete",
        "platform_coupon",
        clean_id,
        json!({ "couponId": clean_id }),
    )
    .await?;
    Ok(Json(json!({ "deleted": true })))
}

pub fn admin_extended_routes() -> Router<AppState> {
    Router::new()
        .route("/v1/admin/products", get(handle_admin_list_products))
        .route(
            "/v1/admin/products/{app_id}/moderation",
            patch(handle_admin_moderate_product),
        )
        .route("/v1/admin/webhooks", get(handle_admin_list_webhooks))
        .route(
            "/v1/admin/webhooks/{delivery_id}/retry",
            post(handle_admin_retry_webhook),
        )
        .route(
            "/v1/admin/coupons",
            get(handle_admin_list_coupons).post(handle_admin_create_coupon),
        )
        .route(
            "/v1/admin/coupons/{coupon_id}",
            delete(handle_admin_delete_coupon),
        )
}
