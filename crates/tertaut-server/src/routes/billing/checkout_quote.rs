use axum::{
    Json,
    extract::{Path, State},
};
use better_auth::integrations::axum::OptionalSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::product_prices_coupons::serialize_price_row;
use crate::{
    auth::AppAuthSchema, error::AppError, routes::products::is_session_product_member,
    services::tier_guard::check_product_and_account_active, state::AppState,
};

pub(crate) struct CheckoutQuote {
    pub builder_id: Uuid,
    pub product_name: String,
    pub product_mode: String,
    pub project_api_key: String,
    pub project_test_api_key: String,
    pub price_id: Option<String>,
    pub pricing_model: String,
    pub billing_interval: Option<String>,
    pub license_type: String,
    pub max_seats: i32,
    pub maintenance_days: Option<i32>,
    pub credits_grant: Option<i64>,
    pub features: Value,
    pub currency: String,
    pub quantity: i32,
    pub list_amount: i64,
    pub discount_amount: i64,
    pub final_amount: i64,
    pub coupon_id: Option<String>,
    pub coupon_code: Option<String>,
}

pub(crate) async fn resolve_checkout_quote(
    db: &sqlx::PgPool,
    app_id: &str,
    price_id: Option<&str>,
    requested_currency: Option<&str>,
    quantity: Option<i32>,
    custom_amount: Option<i64>,
    coupon_code: Option<&str>,
) -> Result<CheckoutQuote, AppError> {
    let proj = sqlx::query(
        "SELECT id, builder_id, api_key, test_api_key, name, COALESCE(mode, 'live') AS mode, price_cents, currency FROM projects WHERE id = $1 LIMIT 1",
    )
    .bind(app_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("produk '{app_id}' tidak ditemukan")))?;

    check_product_and_account_active(db, app_id).await?;

    let builder_id: Uuid = proj.get("builder_id");
    let product_name: String = proj.get("name");
    let product_mode: String = proj.get("mode");
    let project_api_key: String = proj.get("api_key");
    let project_test_api_key: String = proj.get("test_api_key");
    let default_price_cents: i64 = proj.get("price_cents");
    let default_currency: String = proj.get("currency");
    let qty = quantity.unwrap_or(1).clamp(1, 100);

    let price_row = if let Some(pid) = price_id.map(str::trim).filter(|s| !s.is_empty()) {
        let r = sqlx::query(
            r#"
            SELECT id, name, pricing_model, billing_interval, amount_idr, amount_usd_cents,
                   min_amount_idr, license_type, max_seats, maintenance_days, credits_grant, features
            FROM product_prices
            WHERE id = $1 AND app_id = $2 AND active = TRUE
            LIMIT 1
            "#,
        )
        .bind(pid)
        .bind(app_id)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::NotFound("paket harga tidak ditemukan atau tidak aktif".into()))?;
        Some(r)
    } else {
        None
    };

    let (
        resolved_price_id,
        resolved_name,
        pricing_model,
        billing_interval,
        license_type,
        max_seats,
        maintenance_days,
        credits_grant,
        features,
        currency,
        unit_amount,
    ) = if let Some(pr) = price_row {
        let pid: String = pr.get("id");
        let pname: String = pr.get("name");
        let model: String = pr.get("pricing_model");
        let interval: Option<String> = pr.get("billing_interval");
        let amount_idr: i64 = pr.get("amount_idr");
        let amount_usd: i64 = pr.get("amount_usd_cents");
        let min_idr: Option<i64> = pr.get("min_amount_idr");
        let lic_type: String = pr.get("license_type");
        let seats: i32 = pr.get("max_seats");
        let maint: Option<i32> = pr.get("maintenance_days");
        let credits: Option<i64> = pr.get("credits_grant");
        let feats: Value = pr.get("features");

        let cur = match requested_currency
            .map(|s| s.trim().to_ascii_uppercase())
            .as_deref()
        {
            Some("USD") if amount_usd > 0 || model == "pwyw" => "USD".to_string(),
            Some("IDR") if amount_idr > 0 || model == "pwyw" => "IDR".to_string(),
            _ if amount_idr > 0 => "IDR".to_string(),
            _ if amount_usd > 0 => "USD".to_string(),
            _ => "IDR".to_string(),
        };

        let unit = if model == "pwyw" {
            let floor = if cur == "USD" {
                100
            } else {
                min_idr.unwrap_or(10_000)
            };
            let chosen = custom_amount.unwrap_or(if cur == "USD" {
                amount_usd.max(floor)
            } else {
                amount_idr.max(floor)
            });
            if chosen < floor {
                return Err(AppError::BadRequest(format!(
                    "nominal PWYW minimal {floor} {cur}"
                )));
            }
            chosen
        } else if cur == "USD" {
            if amount_usd <= 0 {
                return Err(AppError::BadRequest(
                    "paket ini belum memiliki harga USD".into(),
                ));
            }
            amount_usd
        } else {
            amount_idr
        };

        (
            Some(pid),
            format!("{product_name} — {pname}"),
            model,
            interval,
            lic_type,
            seats,
            maint,
            credits,
            feats,
            cur,
            unit,
        )
    } else {
        (
            None,
            product_name,
            "one_time".to_string(),
            None,
            "node_locked".to_string(),
            3,
            None,
            None,
            json!({ "pro": true }),
            default_currency,
            default_price_cents,
        )
    };

    let list_amount = unit_amount.saturating_mul(i64::from(qty));
    let mut discount_amount = 0i64;
    let mut coupon_id: Option<String> = None;
    let mut resolved_coupon_code: Option<String> = None;

    if let Some(code) = coupon_code.map(str::trim).filter(|s| !s.is_empty()) {
        let crow = sqlx::query(
            r#"
            SELECT id, code, discount_type, discount_value, max_redemptions, redeemed_count, expires_at
            FROM product_coupons
            WHERE app_id = $1 AND UPPER(code) = UPPER($2) AND active = TRUE
            LIMIT 1
            "#,
        )
        .bind(app_id)
        .bind(code)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::BadRequest("kode kupon tidak valid atau tidak aktif".into()))?;

        if let Some(exp) = crow.get::<Option<chrono::DateTime<chrono::Utc>>, _>("expires_at")
            && chrono::Utc::now() > exp
        {
            return Err(AppError::BadRequest("kode kupon sudah kedaluwarsa".into()));
        }
        let redeemed: i32 = crow.get("redeemed_count");
        if let Some(max_red) = crow.get::<Option<i32>, _>("max_redemptions")
            && redeemed >= max_red
        {
            return Err(AppError::BadRequest(
                "kuota penggunaan kupon sudah habis".into(),
            ));
        }

        let dtype: String = crow.get("discount_type");
        let dval: i64 = crow.get("discount_value");
        discount_amount = if dtype == "percent" {
            (list_amount * dval.clamp(0, 100)) / 100
        } else {
            dval.max(0).min(list_amount)
        };
        coupon_id = Some(crow.get("id"));
        resolved_coupon_code = Some(crow.get("code"));
    }

    let final_amount = (list_amount - discount_amount).max(0);
    Ok(CheckoutQuote {
        builder_id,
        product_name: resolved_name,
        product_mode,
        project_api_key,
        project_test_api_key,
        price_id: resolved_price_id,
        pricing_model,
        billing_interval,
        license_type,
        max_seats,
        maintenance_days,
        credits_grant,
        features,
        currency,
        quantity: qty,
        list_amount,
        discount_amount,
        final_amount,
        coupon_id,
        coupon_code: resolved_coupon_code,
    })
}

pub async fn handle_get_checkout_product(
    session: OptionalSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = sqlx::query(
        "SELECT id, builder_id, name, slug, COALESCE(mode, 'live') AS mode, price_cents, currency FROM projects WHERE id = $1 LIMIT 1",
    )
    .bind(app_id.trim())
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("produk '{app_id}' tidak ditemukan")))?;

    check_product_and_account_active(&state.db, app_id.trim()).await?;

    let builder_id: Uuid = row.get("builder_id");
    let product_mode: String = row.get("mode");
    let product_is_test = product_mode.eq_ignore_ascii_case("test");
    let effective_test_mode = state.config.sandbox_mode || product_is_test;
    let viewer_is_member = is_session_product_member(&state.db, &session, app_id.trim()).await;
    let can_test_checkout = effective_test_mode || viewer_is_member;
    let providers: Vec<String> = sqlx::query_scalar(
        "SELECT provider FROM billing_connectors WHERE builder_id = $1 AND enabled = TRUE AND api_key <> ''",
    )
    .bind(builder_id)
    .fetch_all(&state.db)
    .await?;

    let price_rows = sqlx::query(
        r#"
        SELECT id, app_id, name, pricing_model, billing_interval, amount_idr, amount_usd_cents,
               min_amount_idr, license_type, max_seats, maintenance_days, credits_grant,
               features, active, sort_order
        FROM product_prices
        WHERE app_id = $1 AND active = TRUE
        ORDER BY sort_order ASC, created_at ASC
        "#,
    )
    .bind(app_id.trim())
    .fetch_all(&state.db)
    .await?;
    let prices: Vec<Value> = price_rows.iter().map(serialize_price_row).collect();

    let branding_row = sqlx::query(
        "SELECT business_name, support_email, website_url, invoice_footer, logo_url, brand_color, checkout_success_url FROM builders WHERE id = $1 LIMIT 1",
    )
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?;

    let vendor_branding = branding_row.map(|b| {
        json!({
            "businessName": b.get::<String, _>("business_name"),
            "supportEmail": b.get::<String, _>("support_email"),
            "websiteUrl": b.get::<String, _>("website_url"),
            "invoiceFooter": b.get::<String, _>("invoice_footer"),
            "logoUrl": b.get::<String, _>("logo_url"),
            "brandColor": b.get::<String, _>("brand_color"),
            "checkoutSuccessUrl": b.get::<String, _>("checkout_success_url"),
        })
    });

    Ok(Json(json!({
        "appId": row.get::<String, _>("id"),
        "name": row.get::<String, _>("name"),
        "slug": row.get::<String, _>("slug"),
        "productMode": product_mode,
        "priceCents": row.get::<i64, _>("price_cents"),
        "currency": row.get::<String, _>("currency"),
        "sandboxMode": state.config.sandbox_mode,
        "effectiveTestMode": effective_test_mode,
        "canTestCheckout": can_test_checkout,
        "enabledProviders": providers,
        "prices": prices,
        "vendorBranding": vendor_branding,
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidateCouponReq {
    app_id: String,
    price_id: Option<String>,
    code: String,
    currency: Option<String>,
    quantity: Option<i32>,
    custom_amount: Option<i64>,
}

pub async fn handle_validate_coupon(
    State(state): State<AppState>,
    Json(req): Json<ValidateCouponReq>,
) -> Result<Json<Value>, AppError> {
    let quote = resolve_checkout_quote(
        &state.db,
        req.app_id.trim(),
        req.price_id.as_deref(),
        req.currency.as_deref(),
        req.quantity,
        req.custom_amount,
        Some(req.code.trim()),
    )
    .await?;

    Ok(Json(json!({
        "valid": true,
        "code": quote.coupon_code,
        "currency": quote.currency,
        "listAmount": quote.list_amount,
        "discountAmount": quote.discount_amount,
        "finalAmount": quote.final_amount,
    })))
}
