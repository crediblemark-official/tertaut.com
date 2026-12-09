use serde_json::{Value, json};
use sqlx::Row;

use crate::{error::AppError, services::licensing::ensure_product_signing_key, state::AppState};

pub async fn load_product_snapshot(
    state: &AppState,
    app_id: &str,
) -> Result<(Value, Vec<Value>, Vec<Value>, Vec<Value>), AppError> {
    let clean_app_id = app_id.trim();
    let proj = sqlx::query(
        r#"
        SELECT id, name, slug, mode, app_type, product_mode, billing_track,
               price_cents, currency, webhook_url
        FROM projects
        WHERE id = $1
        LIMIT 1
        "#,
    )
    .bind(clean_app_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("produk '{clean_app_id}' tidak ditemukan")))?;

    let (_, public_key_b64) = ensure_product_signing_key(&state.db, clean_app_id).await?;
    let mode: String = proj.get("mode");

    let product = json!({
        "appId": proj.get::<String, _>("id"),
        "name": proj.get::<String, _>("name"),
        "slug": proj.get::<String, _>("slug"),
        "mode": mode,
        "appType": proj.get::<String, _>("app_type"),
        "productMode": proj.get::<String, _>("product_mode"),
        "billingTrack": proj.get::<String, _>("billing_track"),
        "isLiveMode": mode == "live",
        "publicKey": public_key_b64,
        "defaultCurrency": proj.get::<String, _>("currency"),
        "defaultPriceCents": proj.get::<i64, _>("price_cents"),
        "webhookUrl": proj.get::<Option<String>, _>("webhook_url"),
    });

    let price_rows = sqlx::query(
        r#"
        SELECT id, name, pricing_model, billing_interval, amount_idr, amount_usd_cents,
               license_type, max_seats, active, sort_order
        FROM product_prices
        WHERE app_id = $1 AND active = true
        ORDER BY sort_order ASC, created_at ASC
        "#,
    )
    .bind(clean_app_id)
    .fetch_all(&state.db)
    .await?;

    let prices: Vec<Value> = price_rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "name": r.get::<String, _>("name"),
                "pricingModel": r.get::<String, _>("pricing_model"),
                "billingInterval": r.get::<Option<String>, _>("billing_interval"),
                "amountIdr": r.get::<i64, _>("amount_idr"),
                "amountUsdCents": r.get::<i64, _>("amount_usd_cents"),
                "licenseType": r.get::<String, _>("license_type"),
                "maxSeats": r.get::<i32, _>("max_seats"),
                "active": r.get::<bool, _>("active"),
            })
        })
        .collect();

    let ent_rows = sqlx::query(
        "SELECT id, key, name, description FROM entitlements WHERE app_id = $1 ORDER BY created_at ASC",
    )
    .bind(clean_app_id)
    .fetch_all(&state.db)
    .await?;

    let entitlements: Vec<Value> = ent_rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "key": r.get::<String, _>("key"),
                "name": r.get::<String, _>("name"),
                "description": r.get::<Option<String>, _>("description"),
            })
        })
        .collect();

    let map_rows = sqlx::query(
        r#"
        SELECT oe.price_id, oe.entitlement_id, oe.quota_amount, oe.auto_issue_license,
               pp.name AS price_name, e.key AS feature_key
        FROM offering_entitlements oe
        JOIN product_prices pp ON pp.id = oe.price_id
        JOIN entitlements e ON e.id = oe.entitlement_id
        WHERE pp.app_id = $1
        ORDER BY pp.sort_order ASC, e.key ASC
        "#,
    )
    .bind(clean_app_id)
    .fetch_all(&state.db)
    .await?;

    let mappings: Vec<Value> = map_rows
        .into_iter()
        .map(|r| {
            json!({
                "priceId": r.get::<String, _>("price_id"),
                "priceName": r.get::<String, _>("price_name"),
                "entitlementId": r.get::<String, _>("entitlement_id"),
                "featureKey": r.get::<String, _>("feature_key"),
                "quotaAmount": r.get::<Option<i64>, _>("quota_amount"),
                "autoIssueLicense": r.get::<bool, _>("auto_issue_license"),
            })
        })
        .collect();

    Ok((product, prices, entitlements, mappings))
}
