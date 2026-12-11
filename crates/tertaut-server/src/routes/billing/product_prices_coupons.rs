use axum::{
    Json,
    extract::{Path, State},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{error::AppError, routes::products::ProductAuth, state::AppState};

pub(crate) fn serialize_price_row(r: &sqlx::postgres::PgRow) -> Value {
    json!({
        "id": r.get::<String, _>("id"),
        "appId": r.get::<String, _>("app_id"),
        "name": r.get::<String, _>("name"),
        "pricingModel": r.get::<String, _>("pricing_model"),
        "billingInterval": r.get::<Option<String>, _>("billing_interval"),
        "amountIdr": r.get::<i64, _>("amount_idr"),
        "amountUsdCents": r.get::<i64, _>("amount_usd_cents"),
        "minAmountIdr": r.get::<Option<i64>, _>("min_amount_idr"),
        "licenseType": r.get::<String, _>("license_type"),
        "maxSeats": r.get::<i32, _>("max_seats"),
        "maintenanceDays": r.get::<Option<i32>, _>("maintenance_days"),
        "creditsGrant": r.get::<Option<i64>, _>("credits_grant"),
        "features": r.get::<Value, _>("features"),
        "externalPriceId": r.try_get::<Option<String>, _>("external_price_id").ok().flatten(),
        "active": r.get::<bool, _>("active"),
        "sortOrder": r.get::<i32, _>("sort_order"),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductPriceReq {
    name: String,
    pricing_model: Option<String>,
    billing_interval: Option<String>,
    amount_idr: Option<i64>,
    amount_usd_cents: Option<i64>,
    min_amount_idr: Option<i64>,
    license_type: Option<String>,
    max_seats: Option<i32>,
    maintenance_days: Option<i32>,
    credits_grant: Option<i64>,
    features: Option<Value>,
    external_price_id: Option<String>,
    sort_order: Option<i32>,
}

pub async fn handle_list_product_prices(
    auth: ProductAuth,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let ctx = auth.authorize_product(&state.db, &app_id).await?;
    if !ctx.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pengaturan harga produk memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let rows = sqlx::query(
        r#"
        SELECT id, app_id, name, pricing_model, billing_interval, amount_idr, amount_usd_cents,
               min_amount_idr, license_type, max_seats, maintenance_days, credits_grant,
               features, external_price_id, active, sort_order
        FROM product_prices
        WHERE app_id = $1
        ORDER BY sort_order ASC, created_at ASC
        "#,
    )
    .bind(app_id.trim())
    .fetch_all(&state.db)
    .await?;

    let prices: Vec<Value> = rows.iter().map(serialize_price_row).collect();
    Ok(Json(json!({ "prices": prices })))
}

pub async fn handle_create_product_price(
    auth: ProductAuth,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Json(req): Json<CreateProductPriceReq>,
) -> Result<Json<Value>, AppError> {
    let ctx = auth.authorize_product(&state.db, &app_id).await?;
    if !ctx.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pengaturan harga produk memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let name = req.name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("nama paket harga wajib diisi".into()));
    }

    let model = req
        .pricing_model
        .as_deref()
        .unwrap_or("one_time")
        .trim()
        .to_ascii_lowercase();
    if !matches!(
        model.as_str(),
        "one_time" | "subscription" | "perpetual_maintenance" | "credit_pack" | "pwyw"
    ) {
        return Err(AppError::BadRequest(format!(
            "pricingModel tidak valid: {model}"
        )));
    }

    let interval = req
        .billing_interval
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| matches!(s.as_str(), "month" | "year"));
    let license_type = req
        .license_type
        .as_deref()
        .unwrap_or(if model == "perpetual_maintenance" {
            "perpetual_fallback"
        } else {
            "node_locked"
        });
    let id = format!("prc_{}", Uuid::now_v7());

    sqlx::query(
        r#"
        INSERT INTO product_prices
            (id, app_id, name, pricing_model, billing_interval, amount_idr, amount_usd_cents,
             min_amount_idr, license_type, max_seats, maintenance_days, credits_grant, features, external_price_id, sort_order)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
        "#,
    )
    .bind(&id)
    .bind(app_id.trim())
    .bind(name)
    .bind(&model)
    .bind(&interval)
    .bind(req.amount_idr.unwrap_or(0).max(0))
    .bind(req.amount_usd_cents.unwrap_or(0).max(0))
    .bind(req.min_amount_idr.map(|v| v.max(0)))
    .bind(license_type)
    .bind(req.max_seats.unwrap_or(3).max(1))
    .bind(req.maintenance_days.filter(|&d| d > 0))
    .bind(req.credits_grant.filter(|&c| c > 0))
    .bind(req.features.unwrap_or_else(|| json!({ "pro": true })))
    .bind(
        req.external_price_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty()),
    )
    .bind(req.sort_order.unwrap_or(0))
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "id": id, "created": true })))
}

pub async fn handle_delete_product_price(
    auth: ProductAuth,
    State(state): State<AppState>,
    Path((app_id, price_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let ctx = auth.authorize_product(&state.db, &app_id).await?;
    if !ctx.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pengaturan harga produk memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let res = sqlx::query("DELETE FROM product_prices WHERE id = $1 AND app_id = $2")
        .bind(price_id.trim())
        .bind(app_id.trim())
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("paket harga tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductCouponReq {
    code: String,
    discount_type: Option<String>,
    discount_value: i64,
    max_redemptions: Option<i32>,
    expires_in_days: Option<i64>,
}

pub async fn handle_list_product_coupons(
    auth: ProductAuth,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let ctx = auth.authorize_product(&state.db, &app_id).await?;
    if !ctx.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pengaturan harga produk memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let rows = sqlx::query(
        r#"
        SELECT id, app_id, code, discount_type, discount_value, max_redemptions, redeemed_count, expires_at, active
        FROM product_coupons
        WHERE app_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(app_id.trim())
    .fetch_all(&state.db)
    .await?;

    let coupons: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "appId": r.get::<String, _>("app_id"),
                "code": r.get::<String, _>("code"),
                "discountType": r.get::<String, _>("discount_type"),
                "discountValue": r.get::<i64, _>("discount_value"),
                "maxRedemptions": r.get::<Option<i32>, _>("max_redemptions"),
                "redeemedCount": r.get::<i32, _>("redeemed_count"),
                "expiresAt": r.get::<Option<chrono::DateTime<chrono::Utc>>, _>("expires_at"),
                "active": r.get::<bool, _>("active"),
            })
        })
        .collect();
    Ok(Json(json!({ "coupons": coupons })))
}

pub async fn handle_create_product_coupon(
    auth: ProductAuth,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Json(req): Json<CreateProductCouponReq>,
) -> Result<Json<Value>, AppError> {
    let ctx = auth.authorize_product(&state.db, &app_id).await?;
    if !ctx.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pengaturan harga produk memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let code = req.code.trim().to_ascii_uppercase();
    if code.is_empty() || code.len() > 32 {
        return Err(AppError::BadRequest(
            "kode kupon harus 1–32 karakter".into(),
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
    let expires_at = req
        .expires_in_days
        .filter(|&d| d > 0)
        .map(|d| chrono::Utc::now() + chrono::Duration::days(d));
    let id = format!("cpn_{}", Uuid::now_v7());

    sqlx::query(
        r#"
        INSERT INTO product_coupons (id, app_id, code, discount_type, discount_value, max_redemptions, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        "#,
    )
    .bind(&id)
    .bind(app_id.trim())
    .bind(&code)
    .bind(&dtype)
    .bind(req.discount_value)
    .bind(req.max_redemptions.filter(|&m| m > 0))
    .bind(expires_at)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "id": id, "code": code, "created": true })))
}

pub async fn handle_delete_product_coupon(
    auth: ProductAuth,
    State(state): State<AppState>,
    Path((app_id, coupon_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let ctx = auth.authorize_product(&state.db, &app_id).await?;
    if !ctx.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pengaturan harga produk memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let res = sqlx::query("DELETE FROM product_coupons WHERE id = $1 AND app_id = $2")
        .bind(coupon_id.trim())
        .bind(app_id.trim())
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("kupon tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true })))
}
