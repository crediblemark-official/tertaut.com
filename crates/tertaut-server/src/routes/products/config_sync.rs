use axum::{
    Json,
    extract::{Path, State},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use std::collections::HashMap;
use uuid::Uuid;

use super::ownership::ProductAuth;
use crate::{error::AppError, services::licensing::ensure_product_signing_key, state::AppState};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncEntitlementItem {
    pub key: String,
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncPriceItem {
    pub name: String,
    pub pricing_model: Option<String>,
    pub billing_interval: Option<String>,
    pub amount_idr: Option<i64>,
    pub amount_usd_cents: Option<i64>,
    pub license_type: Option<String>,
    pub max_seats: Option<i32>,
    pub entitlement_keys: Option<Vec<String>>,
    pub quota_amount: Option<i64>,
    pub auto_issue_license: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncProductConfigReq {
    pub webhook_url: Option<String>,
    pub entitlements: Option<Vec<SyncEntitlementItem>>,
    pub prices: Option<Vec<SyncPriceItem>>,
}

async fn load_product_snapshot(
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

pub async fn handle_verify_product_config(
    auth: ProductAuth,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let ctx = auth.authorize_product(&state.db, &app_id).await?;
    let (product, prices, entitlements, mappings) = load_product_snapshot(&state, &app_id).await?;
    let has_public_key = product
        .get("publicKey")
        .and_then(|v| v.as_str())
        .is_some_and(|s| !s.is_empty());

    Ok(Json(json!({
        "verified": true,
        "authMode": if ctx.via_api_key { "api_key" } else { "session" },
        "isTestMode": ctx.is_test_mode,
        "product": product,
        "prices": prices,
        "entitlements": entitlements,
        "mappings": mappings,
        "checks": {
            "hasApiKeyAccess": ctx.via_api_key,
            "hasPublicKey": has_public_key,
            "hasActivePrice": !prices.is_empty(),
            "hasEntitlement": !entitlements.is_empty(),
            "hasOfferingMapping": !mappings.is_empty(),
            "readyForCheckout": !prices.is_empty(),
        }
    })))
}

pub async fn handle_sync_product_config(
    auth: ProductAuth,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Json(req): Json<SyncProductConfigReq>,
) -> Result<Json<Value>, AppError> {
    let ctx = auth.authorize_product(&state.db, &app_id).await?;
    let clean_app_id = app_id.trim();

    let mut tx = state.db.begin().await?;

    if let Some(webhook_url) = req.webhook_url.as_deref() {
        let trimmed = webhook_url.trim();
        let value = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        };
        sqlx::query("UPDATE projects SET webhook_url = $1, updated_at = NOW() WHERE id = $2")
            .bind(value)
            .bind(clean_app_id)
            .execute(&mut *tx)
            .await?;
    }

    let mut ent_ids_by_key: HashMap<String, String> = HashMap::new();
    let existing_ents = sqlx::query("SELECT id, key FROM entitlements WHERE app_id = $1")
        .bind(clean_app_id)
        .fetch_all(&mut *tx)
        .await?;
    for r in existing_ents {
        ent_ids_by_key.insert(r.get::<String, _>("key"), r.get::<String, _>("id"));
    }

    if let Some(entitlements) = req.entitlements {
        for item in entitlements {
            let key = item.key.trim().to_ascii_lowercase().replace(' ', "_");
            if key.is_empty() {
                continue;
            }
            let name = item
                .name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&key);
            let new_id = format!("ent_{}", Uuid::now_v7());
            let row = sqlx::query(
                r#"
                INSERT INTO entitlements (id, app_id, key, name, description)
                VALUES ($1, $2, $3, $4, $5)
                ON CONFLICT (app_id, key) DO UPDATE
                SET name = EXCLUDED.name,
                    description = COALESCE(EXCLUDED.description, entitlements.description)
                RETURNING id, key
                "#,
            )
            .bind(&new_id)
            .bind(clean_app_id)
            .bind(&key)
            .bind(name)
            .bind(item.description.as_deref().map(str::trim).unwrap_or(""))
            .fetch_one(&mut *tx)
            .await?;
            ent_ids_by_key.insert(row.get::<String, _>("key"), row.get::<String, _>("id"));
        }
    }

    if let Some(prices) = req.prices {
        for (idx, item) in prices.into_iter().enumerate() {
            let name = item.name.trim();
            if name.is_empty() {
                continue;
            }
            let model = item
                .pricing_model
                .as_deref()
                .unwrap_or("subscription")
                .trim()
                .to_ascii_lowercase();
            let interval = item
                .billing_interval
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let amount_idr = item.amount_idr.unwrap_or(0).max(0);
            let amount_usd = item.amount_usd_cents.unwrap_or(0).max(0);
            let license_type = item
                .license_type
                .as_deref()
                .unwrap_or(if model == "one_time" {
                    "perpetual"
                } else {
                    "subscription"
                })
                .trim()
                .to_ascii_lowercase();
            let max_seats = item.max_seats.unwrap_or(1).max(1);

            let existing_price_id: Option<String> = sqlx::query_scalar(
                "SELECT id FROM product_prices WHERE app_id = $1 AND LOWER(name) = LOWER($2) LIMIT 1",
            )
            .bind(clean_app_id)
            .bind(name)
            .fetch_optional(&mut *tx)
            .await?;

            let price_id = if let Some(pid) = existing_price_id {
                sqlx::query(
                    r#"
                    UPDATE product_prices
                    SET pricing_model = $1,
                        billing_interval = $2,
                        amount_idr = $3,
                        amount_usd_cents = $4,
                        license_type = $5,
                        max_seats = $6,
                        active = true
                    WHERE id = $7
                    "#,
                )
                .bind(&model)
                .bind(interval)
                .bind(amount_idr)
                .bind(amount_usd)
                .bind(&license_type)
                .bind(max_seats)
                .bind(&pid)
                .execute(&mut *tx)
                .await?;
                pid
            } else {
                let pid = format!("prc_{}", Uuid::now_v7());
                sqlx::query(
                    r#"
                    INSERT INTO product_prices
                        (id, app_id, name, pricing_model, billing_interval, amount_idr, amount_usd_cents, license_type, max_seats, active, sort_order)
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, true, $10)
                    "#,
                )
                .bind(&pid)
                .bind(clean_app_id)
                .bind(name)
                .bind(&model)
                .bind(interval)
                .bind(amount_idr)
                .bind(amount_usd)
                .bind(&license_type)
                .bind(max_seats)
                .bind(idx as i32)
                .execute(&mut *tx)
                .await?;
                pid
            };

            if let Some(ent_keys) = item.entitlement_keys {
                for raw_key in ent_keys {
                    let key = raw_key.trim().to_ascii_lowercase().replace(' ', "_");
                    if key.is_empty() {
                        continue;
                    }
                    let ent_id = if let Some(id) = ent_ids_by_key.get(&key) {
                        id.clone()
                    } else {
                        let new_ent_id = format!("ent_{}", Uuid::now_v7());
                        let row = sqlx::query(
                            r#"
                            INSERT INTO entitlements (id, app_id, key, name)
                            VALUES ($1, $2, $3, $4)
                            ON CONFLICT (app_id, key) DO UPDATE SET name = entitlements.name
                            RETURNING id
                            "#,
                        )
                        .bind(&new_ent_id)
                        .bind(clean_app_id)
                        .bind(&key)
                        .bind(&key)
                        .fetch_one(&mut *tx)
                        .await?;
                        let resolved: String = row.get("id");
                        ent_ids_by_key.insert(key.clone(), resolved.clone());
                        resolved
                    };

                    let mapping_id = format!("ofe_{}", Uuid::now_v7());
                    sqlx::query(
                        r#"
                        INSERT INTO offering_entitlements (id, app_id, price_id, entitlement_id, quota_amount, auto_issue_license)
                        VALUES ($1, $2, $3, $4, $5, $6)
                        ON CONFLICT (price_id, entitlement_id) DO UPDATE
                        SET quota_amount = EXCLUDED.quota_amount,
                            auto_issue_license = EXCLUDED.auto_issue_license
                        "#,
                    )
                    .bind(&mapping_id)
                    .bind(clean_app_id)
                    .bind(&price_id)
                    .bind(&ent_id)
                    .bind(item.quota_amount)
                    .bind(item.auto_issue_license.unwrap_or(false))
                    .execute(&mut *tx)
                    .await?;
                }
            }
        }
    }

    tx.commit().await?;

    let (product, prices, entitlements, mappings) = load_product_snapshot(&state, clean_app_id).await?;
    Ok(Json(json!({
        "synced": true,
        "authMode": if ctx.via_api_key { "api_key" } else { "session" },
        "product": product,
        "prices": prices,
        "entitlements": entitlements,
        "mappings": mappings,
    })))
}

pub async fn handle_list_product_transactions(
    auth: ProductAuth,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    auth.authorize_product(&state.db, &app_id).await?;
    let clean_app_id = app_id.trim();

    let rows = sqlx::query(
        r#"
        SELECT id, provider, track, event_type, customer_email,
               gross_amount_cents, fee_cents, net_amount_cents,
               currency, license_key, refunded_at, refund_reason, created_at
        FROM billing_ledger_entries
        WHERE app_id = $1
        ORDER BY created_at DESC
        LIMIT 100
        "#,
    )
    .bind(clean_app_id)
    .fetch_all(&state.db)
    .await?;

    let mut total_gross: i64 = 0;
    let mut total_net: i64 = 0;
    let mut total_fee: i64 = 0;
    let mut refunded_count: i64 = 0;

    let transactions: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            let gross: i64 = r.get("gross_amount_cents");
            let fee: i64 = r.get("fee_cents");
            let net: i64 = r.get("net_amount_cents");
            let refunded_at: Option<chrono::DateTime<chrono::Utc>> = r.get("refunded_at");
            if refunded_at.is_some() {
                refunded_count += 1;
            } else {
                total_gross += gross;
                total_fee += fee;
                total_net += net;
            }
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "provider": r.get::<String, _>("provider"),
                "track": r.get::<String, _>("track"),
                "eventType": r.get::<String, _>("event_type"),
                "customerEmail": r.get::<Option<String>, _>("customer_email"),
                "grossAmountCents": gross,
                "feeCents": fee,
                "netAmountCents": net,
                "currency": r.get::<String, _>("currency"),
                "licenseKey": r.get::<Option<String>, _>("license_key"),
                "refundedAt": refunded_at.map(|d| d.to_rfc3339()),
                "refundReason": r.get::<Option<String>, _>("refund_reason"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({
        "summary": {
            "count": transactions.len(),
            "totalGrossCents": total_gross,
            "totalFeeCents": total_fee,
            "totalNetCents": total_net,
            "refundedCount": refunded_count,
        },
        "transactions": transactions,
    })))
}
