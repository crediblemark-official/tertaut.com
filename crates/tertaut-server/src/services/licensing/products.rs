use chrono::{DateTime, Utc};
use serde::Deserialize;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use super::signing_keys::ensure_product_signing_key;
use crate::{
    error::AppError,
    services::{
        audit::record_audit_log,
        tier_guard::{check_product_quota, resolve_vendor_tier},
    },
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductRequest {
    pub builder_id: Option<Uuid>,
    pub user_id: Option<String>,
    pub builder_email: Option<String>,
    pub builder_name: Option<String>,
    pub name: String,
    pub slug: String,
    pub app_type: Option<String>,
    pub product_mode: Option<String>,
    pub price_cents: Option<i64>,
    pub currency: Option<String>,
    pub plan_name: Option<String>,
    pub pricing_model: Option<String>,
    pub billing_interval: Option<String>,
    pub max_seats: Option<i32>,
    pub license_type: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProductRequest {
    pub name: Option<String>,
    pub mode: Option<String>,
    pub app_type: Option<String>,
    pub product_mode: Option<String>,
    pub lease_ttl_policy: Option<String>,
    pub lease_max_days: Option<i32>,
    pub price_cents: Option<i64>,
    pub currency: Option<String>,
    pub use_managed_payment: Option<bool>,
}

pub async fn create_product(
    db: &PgPool,
    req: CreateProductRequest,
) -> Result<serde_json::Value, AppError> {
    let builder_id = req
        .builder_id
        .ok_or_else(|| AppError::Unauthorized("builder_id required".into()))?;
    let tier = resolve_vendor_tier(db, builder_id).await?;
    check_product_quota(db, builder_id, tier).await?;

    let app_id = format!("app_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let api_key = format!("tt_live_{}", Uuid::new_v4().simple());
    let test_api_key = format!("tt_test_{}", Uuid::new_v4().simple());
    let app_type = req.app_type.as_deref().unwrap_or("desktop_onprem");
    let product_mode = req.product_mode.as_deref().unwrap_or(match app_type {
        "saas_web" | "mobile_app" | "ai_api" => "saas_entitlement",
        _ => "hybrid",
    });
    let billing_track = "managed_mor";
    let price_cents = req.price_cents.unwrap_or(299_000).max(0);
    let currency = req
        .currency
        .as_deref()
        .unwrap_or("IDR")
        .trim()
        .to_ascii_uppercase();
    let email = req
        .builder_email
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("{builder_id}@tertaut.local"));
    let bname = req
        .builder_name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Vendor");

    let builder_exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM builders WHERE id = $1 LIMIT 1")
            .bind(builder_id)
            .fetch_optional(db)
            .await?;

    if builder_exists.is_none() {
        let email_taken: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM builders WHERE LOWER(email) = LOWER($1) LIMIT 1")
                .bind(&email)
                .fetch_optional(db)
                .await?;
        let safe_email = if email_taken.is_some() {
            format!("{builder_id}@tertaut.local")
        } else {
            email
        };

        sqlx::query(
            r#"
            INSERT INTO builders (id, user_id, api_key, email, name)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(builder_id)
        .bind(req.user_id.as_deref())
        .bind(format!("bld_{}", Uuid::new_v4().simple()))
        .bind(&safe_email)
        .bind(bname)
        .execute(db)
        .await?;
    }

    sqlx::query(
        r#"
        INSERT INTO projects (id, api_key, test_api_key, builder_id, name, slug, mode, app_type, product_mode, billing_track, price_cents, currency)
        VALUES ($1, $2, $3, $4, $5, $6, 'live', $7, $8, $9, $10, $11)
        "#,
    )
    .bind(&app_id)
    .bind(&api_key)
    .bind(&test_api_key)
    .bind(builder_id)
    .bind(req.name.trim())
    .bind(req.slug.trim().to_ascii_lowercase())
    .bind(app_type)
    .bind(product_mode)
    .bind(billing_track)
    .bind(price_cents)
    .bind(&currency)
    .execute(db)
    .await?;

    let (_, public_key_b64) = ensure_product_signing_key(db, &app_id).await?;

    // Zero-config onboarding: create real initial product_prices SKU, default pro_access
    // entitlement, and offering_entitlements mapping so /pay/ & hasEntitlement("pro_access") work immediately.
    let plan_name = req
        .plan_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Paket Utama");
    let pricing_model = req
        .pricing_model
        .as_deref()
        .map(str::trim)
        .unwrap_or("one_time");
    let billing_interval = if pricing_model == "subscription" {
        match req.billing_interval.as_deref().map(str::trim) {
            Some("year") => Some("year"),
            _ => Some("month"),
        }
    } else {
        None
    };
    let max_seats = req.max_seats.unwrap_or(3).clamp(1, 10_000);
    let license_type = req
        .license_type
        .as_deref()
        .map(str::trim)
        .unwrap_or("node_locked");
    let (amount_idr, amount_usd_cents) = if currency == "USD" {
        ((price_cents.saturating_mul(160)).max(0), price_cents.max(0))
    } else {
        (price_cents.max(0), ((price_cents / 160).max(100)))
    };
    let default_price_id = format!("prc_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let default_ent_id = format!("ent_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let default_map_id = format!("map_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let auto_issue_license = product_mode != "saas_entitlement";

    sqlx::query(
        r#"
        INSERT INTO product_prices
            (id, app_id, name, pricing_model, billing_interval, amount_idr, amount_usd_cents, license_type, max_seats, active, sort_order)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, TRUE, 0)
        "#,
    )
    .bind(&default_price_id)
    .bind(&app_id)
    .bind(plan_name)
    .bind(pricing_model)
    .bind(billing_interval)
    .bind(amount_idr)
    .bind(amount_usd_cents)
    .bind(license_type)
    .bind(max_seats)
    .execute(db)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO entitlements (id, app_id, key, name, description)
        VALUES ($1, $2, 'pro_access', 'Akses Pro', 'Hak akses utama bawaan produk')
        ON CONFLICT (app_id, key) DO NOTHING
        "#,
    )
    .bind(&default_ent_id)
    .bind(&app_id)
    .execute(db)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO offering_entitlements (id, app_id, price_id, entitlement_id, auto_issue_license)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (price_id, entitlement_id) DO NOTHING
        "#,
    )
    .bind(&default_map_id)
    .bind(&app_id)
    .bind(&default_price_id)
    .bind(&default_ent_id)
    .bind(auto_issue_license)
    .execute(db)
    .await?;

    let _ = record_audit_log(
        db,
        "vendor",
        &builder_id.to_string(),
        Some(&app_id),
        "product.created",
        "project",
        &app_id,
        serde_json::json!({ "name": req.name, "slug": req.slug }),
    )
    .await;

    Ok(serde_json::json!({
        "id": app_id,
        "name": req.name,
        "slug": req.slug,
        "appType": app_type,
        "productMode": product_mode,
        "billingTrack": billing_track,
        "leaseTtlPolicy": "sync_subscription",
        "leaseMaxDays": 7,
        "priceCents": price_cents,
        "currency": currency,
        "apiKey": api_key,
        "testApiKey": test_api_key,
        "publicKeyB64": public_key_b64,
        "defaultPriceId": default_price_id,
        "defaultEntitlementKey": "pro_access",
    }))
}

pub fn mask_api_key(key: &str) -> String {
    let trimmed = key.trim();
    if trimmed.len() >= 12 {
        format!(
            "{}••••{}",
            &trimmed[..8.min(trimmed.len())],
            &trimmed[trimmed.len() - 4..]
        )
    } else if !trimmed.is_empty() {
        "tt_live_••••".to_string()
    } else {
        String::new()
    }
}

pub async fn list_products_for_builder(
    db: &PgPool,
    builder_id: Uuid,
) -> Result<Vec<serde_json::Value>, AppError> {
    let rows = sqlx::query(
        "SELECT id, name, slug, mode, app_type, product_mode, billing_track, lease_ttl_policy, lease_max_days, price_cents, currency, api_key, test_api_key, use_managed_payment, created_at FROM projects WHERE builder_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(builder_id)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| {
            let api_key = r.get::<String, _>("api_key");
            let test_api_key = r.get::<String, _>("test_api_key");
            serde_json::json!({
                "id": r.get::<String, _>("id"),
                "name": r.get::<String, _>("name"),
                "slug": r.get::<String, _>("slug"),
                "mode": r.get::<String, _>("mode"),
                "appType": r.get::<String, _>("app_type"),
                "productMode": r.get::<String, _>("product_mode"),
                "billingTrack": r.get::<String, _>("billing_track"),
                "leaseTtlPolicy": r.get::<String, _>("lease_ttl_policy"),
                "leaseMaxDays": r.get::<i32, _>("lease_max_days"),
                "priceCents": r.get::<i64, _>("price_cents"),
                "currency": r.get::<String, _>("currency"),
                "apiKeyPreview": mask_api_key(&api_key),
                "testApiKeyPreview": mask_api_key(&test_api_key),
                "useManagedPayment": r.get::<bool, _>("use_managed_payment"),
                "checkoutSource": if r.get::<bool, _>("use_managed_payment") { "managed_payment" } else { "none" },
                "createdAt": r.get::<DateTime<Utc>, _>("created_at"),
            })
        })
        .collect())
}

pub async fn rotate_product_api_key(
    db: &PgPool,
    builder_id: Uuid,
    app_id: &str,
    mode: &str,
) -> Result<(String, String), AppError> {
    let is_test = mode.eq_ignore_ascii_case("test");
    let new_key = if is_test {
        format!("tt_test_{}", Uuid::new_v4().simple())
    } else {
        format!("tt_live_{}", Uuid::new_v4().simple())
    };
    let sql = if is_test {
        "UPDATE projects SET test_api_key = $2, updated_at = NOW() WHERE id = $1 RETURNING id"
    } else {
        "UPDATE projects SET api_key = $2, updated_at = NOW() WHERE id = $1 RETURNING id"
    };
    let row = sqlx::query(sql)
        .bind(app_id)
        .bind(&new_key)
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::NotFound("product not found".into()))?;

    let _id: String = row.get("id");
    let preview = mask_api_key(&new_key);
    let _ = record_audit_log(
        db,
        "vendor",
        &builder_id.to_string(),
        Some(app_id),
        "api_key.rotated",
        "project",
        app_id,
        serde_json::json!({ "preview": preview }),
    )
    .await;

    Ok((new_key, preview))
}

pub async fn update_product(
    db: &PgPool,
    app_id: &str,
    req: UpdateProductRequest,
) -> Result<serde_json::Value, AppError> {
    let normalized_mode = req.mode.as_deref().and_then(|m| {
        let low = m.trim().to_ascii_lowercase();
        if low == "live" || low == "test" {
            Some(low)
        } else {
            None
        }
    });
    let row = sqlx::query(
        r#"
        UPDATE projects
        SET name = COALESCE($2, name),
            app_type = COALESCE($3, app_type),
            price_cents = COALESCE($4, price_cents),
            currency = COALESCE($5, currency),
            product_mode = COALESCE($6, product_mode),
            lease_ttl_policy = COALESCE($7, lease_ttl_policy),
            lease_max_days = COALESCE($8, lease_max_days),
            mode = COALESCE($9, mode),
            use_managed_payment = COALESCE($10, use_managed_payment),
            updated_at = NOW()
        WHERE id = $1
        RETURNING id, name, slug, mode, app_type, product_mode, billing_track, lease_ttl_policy, lease_max_days, price_cents, currency, use_managed_payment
        "#,
    )
    .bind(app_id)
    .bind(req.name.as_deref().map(str::trim))
    .bind(req.app_type.as_deref())
    .bind(req.price_cents.map(|c| c.max(0)))
    .bind(
        req.currency
            .as_deref()
            .map(|c| c.trim().to_ascii_uppercase()),
    )
    .bind(req.product_mode.as_deref())
    .bind(req.lease_ttl_policy.as_deref())
    .bind(req.lease_max_days.map(|d| d.clamp(1, 365)))
    .bind(normalized_mode.as_deref())
    .bind(req.use_managed_payment)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound("product not found".into()))?;

    Ok(serde_json::json!({
        "id": row.get::<String, _>("id"),
        "name": row.get::<String, _>("name"),
        "slug": row.get::<String, _>("slug"),
        "mode": row.get::<String, _>("mode"),
        "appType": row.get::<String, _>("app_type"),
        "productMode": row.get::<String, _>("product_mode"),
        "billingTrack": row.get::<String, _>("billing_track"),
        "leaseTtlPolicy": row.get::<String, _>("lease_ttl_policy"),
        "leaseMaxDays": row.get::<i32, _>("lease_max_days"),
        "priceCents": row.get::<i64, _>("price_cents"),
        "currency": row.get::<String, _>("currency"),
        "useManagedPayment": row.get::<bool, _>("use_managed_payment"),
        "checkoutSource": if row.get::<bool, _>("use_managed_payment") { "managed_payment" } else { "none" },
    }))
}

pub async fn delete_product(db: &PgPool, app_id: &str) -> Result<(), AppError> {
    let res = sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(app_id)
        .execute(db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("product not found".into()));
    }
    Ok(())
}
