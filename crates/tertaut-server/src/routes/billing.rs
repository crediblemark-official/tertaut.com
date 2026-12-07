use axum::{
    Json,
    body::Bytes,
    extract::{Path, Query, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id},
    services::{
        billing_connectors::{
            BillingProvider, constant_time_eq, process_provider_webhook,
            verify_provider_webhook_signature,
        },
        email::send_license_delivery_email,
        outbound_webhooks::dispatch_outbound_event,
        package_proxy::{proxy_package_request, validate_safe_external_url},
        tier_guard::PlanTier,
    },
    state::AppState,
};

pub async fn handle_billing_webhook(
    State(state): State<AppState>,
    Path((provider_str, app_id)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, AppError> {
    let provider = BillingProvider::parse(&provider_str)?;
    let payload: Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("invalid webhook JSON: {e}")))?;

    let secret_opt = sqlx::query_scalar::<_, String>(
        r#"
        SELECT bc.webhook_secret
        FROM billing_connectors bc
        JOIN projects p ON p.builder_id = bc.builder_id
        WHERE p.id = $1 AND bc.provider = $2 AND bc.enabled = TRUE
        LIMIT 1
        "#,
    )
    .bind(&app_id)
    .bind(provider.as_str())
    .fetch_optional(&state.db)
    .await?;

    if let Some(secret) = secret_opt {
        if !secret.trim().is_empty()
            && !verify_provider_webhook_signature(provider, &secret, &headers, &body, &payload)
        {
            return Err(AppError::Unauthorized("invalid or missing webhook signature".into()));
        }
    }

    let event_id = payload
        .get("id")
        .or_else(|| payload.get("event_id"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("hash_{}", hex::encode(Sha256::digest(&body))));

    let event_type = payload
        .get("type")
        .or_else(|| payload.get("event"))
        .and_then(|v| v.as_str())
        .unwrap_or("payment.completed")
        .to_string();

    let customer_email = payload
        .pointer("/data/customer/email")
        .or_else(|| payload.pointer("/data/email"))
        .or_else(|| payload.get("customer_email"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let outcome = process_provider_webhook(
        &state.db,
        provider,
        &app_id,
        &event_id,
        &event_type,
        customer_email.as_deref(),
        payload,
    )
    .await?;

    if outcome.action == "issued" {
        if let (Some(email), Some(key)) = (customer_email.as_deref(), outcome.license_key.as_deref()) {
            let _ = send_license_delivery_email(&state.http, &state.config, email, &app_id, key).await;
            dispatch_outbound_event(
                state.db.clone(),
                state.http.clone(),
                app_id.clone(),
                "payment.succeeded".into(),
                json!({ "email": email, "licenseKey": key, "provider": provider.as_str() }),
            );
        }
    } else if outcome.action == "revoked" {
        if let Some(key) = outcome.license_key.as_deref() {
            dispatch_outbound_event(
                state.db.clone(),
                state.http.clone(),
                app_id.clone(),
                "license.revoked".into(),
                json!({ "licenseKey": key, "provider": provider.as_str() }),
            );
        }
    }

    Ok(Json(serde_json::to_value(outcome).map_err(anyhow::Error::from)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertBillingConnectorReq {
    provider: String,
    webhook_secret: String,
    api_key: Option<String>,
    enabled: Option<bool>,
}

pub async fn handle_list_billing_connectors(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = sqlx::query(
        "SELECT id, provider, track, enabled, (api_key <> '') AS has_api_key, (webhook_secret <> '') AS has_webhook_secret, updated_at FROM billing_connectors WHERE builder_id = $1 ORDER BY provider ASC",
    )
    .bind(builder_id)
    .fetch_all(&state.db)
    .await?;
    let connectors: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "provider": r.get::<String, _>("provider"),
                "track": r.get::<String, _>("track"),
                "enabled": r.get::<bool, _>("enabled"),
                "hasApiKey": r.get::<bool, _>("has_api_key"),
                "hasWebhookSecret": r.get::<bool, _>("has_webhook_secret"),
                "updatedAt": r.get::<chrono::DateTime<chrono::Utc>, _>("updated_at"),
            })
        })
        .collect();
    Ok(Json(json!({ "connectors": connectors })))
}

pub async fn handle_upsert_billing_connector(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpsertBillingConnectorReq>,
) -> Result<Json<Value>, AppError> {
    let provider = BillingProvider::parse(&req.provider)?;
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let id = format!("bcn_{}", Uuid::now_v7());
    sqlx::query(
        r#"
        INSERT INTO billing_connectors (id, builder_id, provider, track, webhook_secret, api_key, enabled)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (builder_id, provider) DO UPDATE
        SET webhook_secret = CASE WHEN EXCLUDED.webhook_secret = '' THEN billing_connectors.webhook_secret ELSE EXCLUDED.webhook_secret END,
            api_key = CASE WHEN EXCLUDED.api_key = '' THEN billing_connectors.api_key ELSE EXCLUDED.api_key END,
            enabled = EXCLUDED.enabled,
            updated_at = NOW()
        "#,
    )
    .bind(&id)
    .bind(builder_id)
    .bind(provider.as_str())
    .bind(provider.track())
    .bind(req.webhook_secret.trim())
    .bind(req.api_key.as_deref().unwrap_or("").trim())
    .bind(req.enabled.unwrap_or(true))
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "saved": true, "provider": provider.as_str(), "track": provider.track() })))
}

pub async fn handle_delete_billing_connector(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(provider_str): Path<String>,
) -> Result<Json<Value>, AppError> {
    let provider = BillingProvider::parse(&provider_str)?;
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let res = sqlx::query("DELETE FROM billing_connectors WHERE builder_id = $1 AND provider = $2")
        .bind(builder_id)
        .bind(provider.as_str())
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("konektor billing tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true, "provider": provider.as_str() })))
}

pub async fn handle_package_proxy(
    State(state): State<AppState>,
    Path((ecosystem, app_id, subpath)): Path<(String, String, String)>,
    headers: HeaderMap,
) -> Result<axum::response::Response, AppError> {
    proxy_package_request(&state.db, &state.http, &app_id, &ecosystem, &subpath, &headers).await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyListQuery {
    app_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertProxyUpstreamReq {
    app_id: String,
    ecosystem: String,
    upstream_url: String,
    upstream_token: Option<String>,
    required_feature: Option<String>,
    enabled: Option<bool>,
}

pub async fn handle_list_proxy_upstreams(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<ProxyListQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
        sqlx::query(
            "SELECT id, app_id, ecosystem, upstream_url, required_feature, enabled FROM package_proxy_upstreams WHERE app_id = $1 ORDER BY created_at DESC LIMIT 100",
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT pu.id, pu.app_id, pu.ecosystem, pu.upstream_url, pu.required_feature, pu.enabled
            FROM package_proxy_upstreams pu
            JOIN projects p ON p.id = pu.app_id
            WHERE p.builder_id = $1
            ORDER BY pu.created_at DESC
            LIMIT 100
            "#,
        )
        .bind(builder_id)
        .fetch_all(&state.db)
        .await?
    };

    let upstreams: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "appId": r.get::<String, _>("app_id"),
                "ecosystem": r.get::<String, _>("ecosystem"),
                "upstreamUrl": r.get::<String, _>("upstream_url"),
                "requiredFeature": r.get::<Option<String>, _>("required_feature"),
                "enabled": r.get::<bool, _>("enabled"),
            })
        })
        .collect();
    Ok(Json(json!({ "upstreams": upstreams })))
}

pub async fn handle_upsert_proxy_upstream(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpsertProxyUpstreamReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;

    let eco = req.ecosystem.trim().to_ascii_lowercase();
    if !matches!(eco.as_str(), "npm" | "composer" | "cargo" | "docker" | "github") {
        return Err(AppError::BadRequest(format!("unsupported ecosystem: {eco}")));
    }

    let safe_url = validate_safe_external_url(&req.upstream_url).await?;
    let id = format!("pxy_{}", Uuid::now_v7());
    sqlx::query(
        r#"
        INSERT INTO package_proxy_upstreams (id, app_id, ecosystem, upstream_url, upstream_token, required_feature, enabled)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (app_id, ecosystem) DO UPDATE
        SET upstream_url = EXCLUDED.upstream_url,
            upstream_token = CASE WHEN EXCLUDED.upstream_token = '' THEN package_proxy_upstreams.upstream_token ELSE EXCLUDED.upstream_token END,
            required_feature = EXCLUDED.required_feature,
            enabled = EXCLUDED.enabled
        "#,
    )
    .bind(&id)
    .bind(req.app_id.trim())
    .bind(&eco)
    .bind(safe_url.as_str().trim_end_matches('/'))
    .bind(req.upstream_token.as_deref().unwrap_or("").trim())
    .bind(&req.required_feature)
    .bind(req.enabled.unwrap_or(true))
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "saved": true, "appId": req.app_id, "ecosystem": eco })))
}

pub async fn handle_delete_proxy_upstream(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(upstream_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let res = sqlx::query(
        r#"
        DELETE FROM package_proxy_upstreams pu
        USING projects p
        WHERE pu.app_id = p.id AND pu.id = $1 AND p.builder_id = $2
        "#,
    )
    .bind(&upstream_id)
    .bind(builder_id)
    .execute(&state.db)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("proxy upstream tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true, "id": upstream_id })))
}

pub async fn handle_get_account_plan(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let user_id = builder_id.to_string();
    let sub = sqlx::query(
        "SELECT plan_tier, status, billing_provider FROM vendor_subscriptions WHERE user_id = $1",
    )
    .bind(&user_id)
    .fetch_optional(&state.db)
    .await?;

    let raw_tier = sub.as_ref().map(|r| r.get::<String, _>("plan_tier"));
    let tier = PlanTier::from_str_or_default(raw_tier.as_deref().or(Some("free")));
    let status = sub
        .as_ref()
        .map(|r| r.get::<String, _>("status"))
        .unwrap_or_else(|| "active".to_string());
    let billing_provider = sub
        .as_ref()
        .and_then(|r| r.get::<Option<String>, _>("billing_provider"));

    let active_activations: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM license_activations la
        JOIN licenses l ON l.id = la.license_id
        JOIN projects p ON p.id = l.app_id
        WHERE p.builder_id = $1 AND l.status = 'ACTIVE'
        "#,
    )
    .bind(builder_id)
    .fetch_one(&state.db)
    .await?;

    let total_products: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM projects WHERE builder_id = $1",
    )
    .bind(builder_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({
        "planTier": tier,
        "status": status,
        "billingProvider": billing_provider,
        "sandboxMode": state.config.sandbox_mode,
        "usage": {
            "activeActivations": active_activations,
            "maxActiveActivations": tier.max_active_activations(),
            "productsCount": total_products,
            "maxProducts": tier.max_products(),
        },
        "capabilities": {
            "floating": tier.allows_floating(),
            "customDomain": tier.allows_custom_domain(),
            "resellerPortal": tier.allows_reseller_portal(),
            "airgap": tier.allows_airgap(),
        }
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccountPlanReq {
    plan_tier: String,
    billing_provider: Option<String>,
}

pub async fn handle_update_account_plan(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpdateAccountPlanReq>,
) -> Result<Json<Value>, AppError> {
    let user_id = resolve_builder_id(&state.db, &session).await?.to_string();
    let normalized = match req.plan_tier.trim().to_ascii_lowercase().as_str() {
        "free" => "free",
        "indie_pro" | "pro" | "indie" => "indie_pro",
        "scale" => "scale",
        "enterprise" => "enterprise",
        other => return Err(AppError::BadRequest(format!("unsupported plan tier: {other}"))),
    };

    if normalized != "free" && !state.config.sandbox_mode {
        return Err(AppError::Forbidden(
            "upgrade ke paket berbayar wajib melalui pembayaran checkout terverifikasi (atau aktifkan TERTAUT_SANDBOX_MODE untuk testing lokal)".into(),
        ));
    }

    sqlx::query(
        r#"
        INSERT INTO vendor_subscriptions (user_id, plan_tier, status, billing_provider, updated_at)
        VALUES ($1, $2, 'active', $3, NOW())
        ON CONFLICT (user_id) DO UPDATE
        SET plan_tier = EXCLUDED.plan_tier,
            status = 'active',
            billing_provider = COALESCE(EXCLUDED.billing_provider, vendor_subscriptions.billing_provider),
            updated_at = NOW()
        "#,
    )
    .bind(&user_id)
    .bind(normalized)
    .bind(req.billing_provider.as_deref())
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "updated": true,
        "planTier": normalized,
        "status": "active",
        "sandboxMode": state.config.sandbox_mode,
    })))
}

pub async fn handle_list_billing_ledger(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = sqlx::query(
        r#"
        SELECT ble.id, ble.app_id, p.name AS product_name, ble.provider, ble.track, ble.event_type,
               ble.customer_email, ble.gross_amount_cents, ble.fee_cents, ble.net_amount_cents,
               ble.currency, ble.license_key, ble.created_at
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1
        ORDER BY ble.created_at DESC
        LIMIT 100
        "#,
    )
    .bind(builder_id)
    .fetch_all(&state.db)
    .await?;

    let entries: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "appId": r.get::<String, _>("app_id"),
                "productName": r.get::<String, _>("product_name"),
                "provider": r.get::<String, _>("provider"),
                "track": r.get::<String, _>("track"),
                "eventType": r.get::<String, _>("event_type"),
                "customerEmail": r.get::<Option<String>, _>("customer_email"),
                "grossAmountCents": r.get::<i64, _>("gross_amount_cents"),
                "feeCents": r.get::<i64, _>("fee_cents"),
                "netAmountCents": r.get::<i64, _>("net_amount_cents"),
                "currency": r.get::<String, _>("currency"),
                "licenseKey": r.get::<Option<String>, _>("license_key"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "entries": entries })))
}

fn serialize_price_row(r: &sqlx::postgres::PgRow) -> Value {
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
    sort_order: Option<i32>,
}

pub async fn handle_list_product_prices(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
    let rows = sqlx::query(
        r#"
        SELECT id, app_id, name, pricing_model, billing_interval, amount_idr, amount_usd_cents,
               min_amount_idr, license_type, max_seats, maintenance_days, credits_grant,
               features, active, sort_order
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
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Json(req): Json<CreateProductPriceReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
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
        return Err(AppError::BadRequest(format!("pricingModel tidak valid: {model}")));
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
             min_amount_idr, license_type, max_seats, maintenance_days, credits_grant, features, sort_order)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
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
    .bind(req.sort_order.unwrap_or(0))
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "id": id, "created": true })))
}

pub async fn handle_delete_product_price(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path((app_id, price_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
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
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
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
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Json(req): Json<CreateProductCouponReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
    let code = req.code.trim().to_ascii_uppercase();
    if code.is_empty() || code.len() > 32 {
        return Err(AppError::BadRequest("kode kupon harus 1–32 karakter".into()));
    }
    let dtype = req
        .discount_type
        .as_deref()
        .unwrap_or("percent")
        .trim()
        .to_ascii_lowercase();
    if !matches!(dtype.as_str(), "percent" | "fixed") {
        return Err(AppError::BadRequest("discountType harus percent atau fixed".into()));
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
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path((app_id, coupon_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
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

struct CheckoutQuote {
    builder_id: Uuid,
    product_name: String,
    project_api_key: String,
    price_id: Option<String>,
    pricing_model: String,
    billing_interval: Option<String>,
    license_type: String,
    max_seats: i32,
    maintenance_days: Option<i32>,
    credits_grant: Option<i64>,
    features: Value,
    currency: String,
    quantity: i32,
    list_amount: i64,
    discount_amount: i64,
    final_amount: i64,
    coupon_id: Option<String>,
    coupon_code: Option<String>,
}

async fn resolve_checkout_quote(
    db: &sqlx::PgPool,
    app_id: &str,
    price_id: Option<&str>,
    requested_currency: Option<&str>,
    quantity: Option<i32>,
    custom_amount: Option<i64>,
    coupon_code: Option<&str>,
) -> Result<CheckoutQuote, AppError> {
    let proj = sqlx::query(
        "SELECT id, builder_id, api_key, name, price_cents, currency FROM projects WHERE id = $1 LIMIT 1",
    )
    .bind(app_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("produk '{app_id}' tidak ditemukan")))?;

    let builder_id: Uuid = proj.get("builder_id");
    let product_name: String = proj.get("name");
    let project_api_key: String = proj.get("api_key");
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

        let cur = match requested_currency.map(|s| s.trim().to_ascii_uppercase()).as_deref() {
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
            let chosen = custom_amount.unwrap_or(if cur == "USD" { amount_usd.max(floor) } else { amount_idr.max(floor) });
            if chosen < floor {
                return Err(AppError::BadRequest(format!(
                    "nominal PWYW minimal {floor} {cur}"
                )));
            }
            chosen
        } else if cur == "USD" {
            if amount_usd <= 0 {
                return Err(AppError::BadRequest("paket ini belum memiliki harga USD".into()));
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

        if let Some(exp) = crow.get::<Option<chrono::DateTime<chrono::Utc>>, _>("expires_at") {
            if chrono::Utc::now() > exp {
                return Err(AppError::BadRequest("kode kupon sudah kedaluwarsa".into()));
            }
        }
        let redeemed: i32 = crow.get("redeemed_count");
        if let Some(max_red) = crow.get::<Option<i32>, _>("max_redemptions") {
            if redeemed >= max_red {
                return Err(AppError::BadRequest("kuota penggunaan kupon sudah habis".into()));
            }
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
        project_api_key,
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
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let row = sqlx::query(
        "SELECT id, builder_id, name, slug, price_cents, currency FROM projects WHERE id = $1 LIMIT 1",
    )
    .bind(app_id.trim())
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("produk '{app_id}' tidak ditemukan")))?;

    let builder_id: Uuid = row.get("builder_id");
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

    Ok(Json(json!({
        "appId": row.get::<String, _>("id"),
        "name": row.get::<String, _>("name"),
        "slug": row.get::<String, _>("slug"),
        "priceCents": row.get::<i64, _>("price_cents"),
        "currency": row.get::<String, _>("currency"),
        "sandboxMode": state.config.sandbox_mode,
        "enabledProviders": providers,
        "prices": prices,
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckoutSessionReq {
    app_id: String,
    customer_email: String,
    payment_method: Option<String>,
    price_id: Option<String>,
    currency: Option<String>,
    quantity: Option<i32>,
    custom_amount: Option<i64>,
    coupon_code: Option<String>,
    override_amount_cents: Option<i64>,
    description: Option<String>,
}

pub async fn handle_create_checkout_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CheckoutSessionReq>,
) -> Result<Json<Value>, AppError> {
    let app_id = req.app_id.trim();
    let email = req.customer_email.trim().to_ascii_lowercase();
    if app_id.is_empty() || !email.contains('@') {
        return Err(AppError::BadRequest("appId dan customerEmail valid wajib diisi".into()));
    }

    let quote = resolve_checkout_quote(
        &state.db,
        app_id,
        req.price_id.as_deref(),
        req.currency.as_deref(),
        req.quantity,
        req.custom_amount,
        req.coupon_code.as_deref(),
    )
    .await?;

    let mut amount_to_charge = quote.final_amount;
    let mut description = quote.product_name.clone();

    if let Some(override_amt) = req.override_amount_cents {
        let bearer = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(str::trim)
            .unwrap_or("");
        if bearer.is_empty() || !constant_time_eq(quote.project_api_key.as_bytes(), bearer.as_bytes()) {
            return Err(AppError::Unauthorized(
                "overrideAmountCents memerlukan Authorization: Bearer <projectApiKey> S2S".into(),
            ));
        }
        if override_amt < 0 {
            return Err(AppError::BadRequest("overrideAmountCents tidak boleh negatif".into()));
        }
        amount_to_charge = override_amt;
        if let Some(desc) = req.description.as_deref().filter(|s| !s.trim().is_empty()) {
            description = desc.trim().to_string();
        }
    }

    let method = req.payment_method.as_deref().unwrap_or("qris").to_ascii_lowercase();
    let preferred_provider = if method == "card" || quote.currency == "USD" {
        "stripe"
    } else {
        "mayar"
    };
    let connector = sqlx::query(
        r#"
        SELECT provider, api_key FROM billing_connectors
        WHERE builder_id = $1 AND enabled = TRUE AND api_key <> ''
        ORDER BY CASE WHEN provider = $2 THEN 0 ELSE 1 END
        LIMIT 1
        "#,
    )
    .bind(quote.builder_id)
    .bind(preferred_provider)
    .fetch_optional(&state.db)
    .await?;

    if amount_to_charge > 0 {
        if let Some(conn) = connector {
            let provider: String = conn.get("provider");
            let api_key: String = conn.get("api_key");
            let base_url = state.config.better_auth_url.trim_end_matches('/');

            if provider == "xendit" {
                let ext_id = format!("trt_{}", Uuid::now_v7());
                let resp = state
                    .http
                    .post("https://api.xendit.co/v2/invoices")
                    .basic_auth(api_key, Some(""))
                    .json(&json!({
                        "external_id": ext_id,
                        "amount": amount_to_charge,
                        "payer_email": email,
                        "description": format!("Lisensi {description} ({app_id})"),
                        "currency": quote.currency,
                        "success_redirect_url": format!("{base_url}/portal/"),
                    }))
                    .send()
                    .await
                    .map_err(|e| AppError::Internal(anyhow::anyhow!("Xendit checkout gagal: {e}")))?;

                if resp.status().is_success() {
                    let body: Value = resp.json().await.unwrap_or_default();
                    if let Some(url) = body.get("invoice_url").and_then(|v| v.as_str()) {
                        return Ok(Json(json!({
                            "mode": "live",
                            "provider": "xendit",
                            "checkoutUrl": url,
                            "amountCents": amount_to_charge,
                            "currency": quote.currency,
                        })));
                    }
                }
            } else if provider == "mayar" {
                let resp = state
                    .http
                    .post("https://api.mayar.id/hl/v1/payment/create")
                    .bearer_auth(api_key)
                    .json(&json!({
                        "name": email,
                        "email": email,
                        "amount": amount_to_charge,
                        "description": format!("Lisensi {description} ({app_id})"),
                        "redirectUrl": format!("{base_url}/portal/"),
                    }))
                    .send()
                    .await
                    .map_err(|e| AppError::Internal(anyhow::anyhow!("Mayar checkout gagal: {e}")))?;

                if resp.status().is_success() {
                    let body: Value = resp.json().await.unwrap_or_default();
                    if let Some(url) = body.pointer("/data/link").and_then(|v| v.as_str()) {
                        return Ok(Json(json!({
                            "mode": "live",
                            "provider": "mayar",
                            "checkoutUrl": url,
                            "amountCents": amount_to_charge,
                            "currency": quote.currency,
                        })));
                    }
                }
            } else if provider == "stripe" {
                let unit_amount = amount_to_charge.to_string();
                let cur_lower = quote.currency.to_ascii_lowercase();
                let form = [
                    ("mode", "payment".to_string()),
                    ("customer_email", email.clone()),
                    ("line_items[0][price_data][currency]", cur_lower),
                    ("line_items[0][price_data][product_data][name]", description.clone()),
                    ("line_items[0][price_data][unit_amount]", unit_amount),
                    ("line_items[0][quantity]", "1".to_string()),
                    ("success_url", format!("{base_url}/portal/")),
                    ("cancel_url", format!("{base_url}/pay/?app={app_id}")),
                ];
                let resp = state
                    .http
                    .post("https://api.stripe.com/v1/checkout/sessions")
                    .bearer_auth(api_key)
                    .form(&form)
                    .send()
                    .await
                    .map_err(|e| AppError::Internal(anyhow::anyhow!("Stripe checkout gagal: {e}")))?;

                if resp.status().is_success() {
                    let body: Value = resp.json().await.unwrap_or_default();
                    if let Some(url) = body.get("url").and_then(|v| v.as_str()) {
                        return Ok(Json(json!({
                            "mode": "live",
                            "provider": "stripe",
                            "checkoutUrl": url,
                            "amountCents": amount_to_charge,
                            "currency": quote.currency,
                        })));
                    }
                }
            }
        }
    }

    if state.config.sandbox_mode {
        return Ok(Json(json!({
            "mode": "sandbox",
            "canSimulate": true,
            "appId": app_id,
            "priceId": quote.price_id,
            "productName": description,
            "listAmount": quote.list_amount,
            "discountAmount": quote.discount_amount,
            "amountCents": amount_to_charge,
            "currency": quote.currency,
        })));
    }

    Err(AppError::BadRequest(
        "belum ada gateway pembayaran live dengan API Key aktif untuk produk ini".into(),
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostedCheckoutCompleteReq {
    app_id: String,
    customer_email: String,
    payment_method: Option<String>,
    price_id: Option<String>,
    currency: Option<String>,
    quantity: Option<i32>,
    custom_amount: Option<i64>,
    coupon_code: Option<String>,
}

pub async fn handle_hosted_checkout_complete(
    State(state): State<AppState>,
    Json(req): Json<HostedCheckoutCompleteReq>,
) -> Result<Json<Value>, AppError> {
    if !state.config.sandbox_mode {
        return Err(AppError::Forbidden(
            "sandbox instant checkout dinonaktifkan di mode produksi".into(),
        ));
    }

    let app_id = req.app_id.trim();
    let email = req.customer_email.trim().to_ascii_lowercase();
    if app_id.is_empty() || !email.contains('@') {
        return Err(AppError::BadRequest("appId dan customerEmail valid wajib diisi".into()));
    }

    let quote = resolve_checkout_quote(
        &state.db,
        app_id,
        req.price_id.as_deref(),
        req.currency.as_deref(),
        req.quantity,
        req.custom_amount,
        req.coupon_code.as_deref(),
    )
    .await?;

    let method = req.payment_method.as_deref().unwrap_or("qris").to_ascii_lowercase();
    let provider = if method == "card" || quote.currency == "USD" {
        BillingProvider::Stripe
    } else {
        BillingProvider::Mayar
    };
    let event_id = format!("chk_sbx_{}", Uuid::now_v7());

    let outcome = process_provider_webhook(
        &state.db,
        provider,
        app_id,
        &event_id,
        "payment.succeeded",
        Some(&email),
        json!({
            "id": event_id,
            "event": "payment.succeeded",
            "sandbox": true,
            "data": {
                "amount": quote.final_amount,
                "currency": quote.currency,
                "method": method,
                "priceId": quote.price_id,
                "couponCode": quote.coupon_code,
                "customer": { "email": email }
            }
        }),
    )
    .await?;

    if let Some(key) = outcome.license_key.as_deref() {
        let total_seats = quote.max_seats.saturating_mul(quote.quantity).max(1);
        let maint_exp = quote
            .maintenance_days
            .map(|d| chrono::Utc::now() + chrono::Duration::days(i64::from(d)));
        let sub_exp = if quote.pricing_model == "subscription" {
            let days = if quote.billing_interval.as_deref() == Some("year") {
                365
            } else {
                30
            };
            Some(chrono::Utc::now() + chrono::Duration::days(days))
        } else {
            None
        };

        let _ = sqlx::query(
            r#"
            UPDATE licenses
            SET license_type = $2,
                max_seats = $3,
                maintenance_expires_at = $4,
                expires_at = $5,
                features = $6
            WHERE license_key = $1
            "#,
        )
        .bind(key)
        .bind(&quote.license_type)
        .bind(total_seats)
        .bind(maint_exp)
        .bind(sub_exp)
        .bind(&quote.features)
        .execute(&state.db)
        .await;

        if let Some(credits) = quote.credits_grant {
            let total_credits = credits.saturating_mul(i64::from(quote.quantity));
            if total_credits > 0 {
                let _ = sqlx::query(
                    r#"
                    INSERT INTO credit_wallets (id, app_id, customer_email, balance_credits, updated_at)
                    VALUES ($1, $2, $3, $4, NOW())
                    ON CONFLICT (app_id, customer_email) DO UPDATE
                    SET balance_credits = credit_wallets.balance_credits + EXCLUDED.balance_credits,
                        updated_at = NOW()
                    "#,
                )
                .bind(Uuid::now_v7())
                .bind(app_id)
                .bind(&email)
                .bind(total_credits)
                .execute(&state.db)
                .await;
            }
        }

        if let Some(cid) = quote.coupon_id.as_deref() {
            let _ = sqlx::query(
                "UPDATE product_coupons SET redeemed_count = redeemed_count + 1 WHERE id = $1",
            )
            .bind(cid)
            .execute(&state.db)
            .await;
        }

        let _ = send_license_delivery_email(&state.http, &state.config, &email, app_id, key).await;
    }

    Ok(Json(json!({
        "ok": true,
        "sandbox": true,
        "appId": app_id,
        "priceId": quote.price_id,
        "amountCents": quote.final_amount,
        "currency": quote.currency,
        "licenseKey": outcome.license_key,
        "portalUrl": "/portal/"
    })))
}

pub async fn handle_get_payouts(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let user_id = builder_id.to_string();

    let settled_cents: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(ble.net_amount_cents), 0)::BIGINT
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1 AND ble.created_at <= NOW() - INTERVAL '1 day'
        "#,
    )
    .bind(builder_id)
    .fetch_one(&state.db)
    .await?;

    let pending_cents: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(ble.net_amount_cents), 0)::BIGINT
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1 AND ble.created_at > NOW() - INTERVAL '1 day'
        "#,
    )
    .bind(builder_id)
    .fetch_one(&state.db)
    .await?;

    let withdrawn_cents: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount_cents), 0)::BIGINT FROM payout_requests WHERE user_id = $1 AND status IN ('PENDING', 'PAID')",
    )
    .bind(&user_id)
    .fetch_one(&state.db)
    .await?;

    let rows = sqlx::query(
        "SELECT id, destination_type, destination_label, amount_cents, currency, status, created_at FROM payout_requests WHERE user_id = $1 ORDER BY created_at DESC LIMIT 50",
    )
    .bind(&user_id)
    .fetch_all(&state.db)
    .await?;

    let payouts: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "destinationType": r.get::<String, _>("destination_type"),
                "destinationLabel": r.get::<String, _>("destination_label"),
                "amountCents": r.get::<i64, _>("amount_cents"),
                "currency": r.get::<String, _>("currency"),
                "status": r.get::<String, _>("status"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({
        "availableCents": (settled_cents - withdrawn_cents).max(0),
        "pendingSettlementCents": pending_cents.max(0),
        "withdrawnCents": withdrawn_cents,
        "payouts": payouts
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestPayoutReq {
    destination_type: String,
    destination_label: String,
    amount_cents: i64,
    currency: Option<String>,
}

pub async fn handle_request_payout(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<RequestPayoutReq>,
) -> Result<Json<Value>, AppError> {
    if req.amount_cents <= 0 || req.destination_label.trim().is_empty() {
        return Err(AppError::BadRequest("nominal dan tujuan payout wajib diisi".into()));
    }
    let dtype = match req.destination_type.trim().to_ascii_lowercase().as_str() {
        "bank_local" | "usdc" => req.destination_type.trim().to_ascii_lowercase(),
        other => return Err(AppError::BadRequest(format!("unsupported destinationType: {other}"))),
    };
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let user_id = builder_id.to_string();

    let mut tx = state.db.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&user_id)
        .execute(&mut *tx)
        .await?;

    let settled_cents: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(ble.net_amount_cents), 0)::BIGINT
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1 AND ble.created_at <= NOW() - INTERVAL '1 day'
        "#,
    )
    .bind(builder_id)
    .fetch_one(&mut *tx)
    .await?;

    let withdrawn_cents: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount_cents), 0)::BIGINT FROM payout_requests WHERE user_id = $1 AND status IN ('PENDING', 'PAID')",
    )
    .bind(&user_id)
    .fetch_one(&mut *tx)
    .await?;

    let available = (settled_cents - withdrawn_cents).max(0);
    if req.amount_cents > available {
        return Err(AppError::BadRequest(format!(
            "saldo tersedia tidak mencukupi (diminta {}, tersedia {})",
            req.amount_cents, available
        )));
    }

    let id = Uuid::now_v7();
    let currency = req
        .currency
        .unwrap_or_else(|| if dtype == "usdc" { "USDC".into() } else { "IDR".into() });

    sqlx::query(
        "INSERT INTO payout_requests (id, user_id, destination_type, destination_label, amount_cents, currency, status) VALUES ($1, $2, $3, $4, $5, $6, 'PENDING')",
    )
    .bind(id)
    .bind(&user_id)
    .bind(&dtype)
    .bind(req.destination_label.trim())
    .bind(req.amount_cents)
    .bind(&currency)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(json!({ "id": id.to_string(), "status": "PENDING" })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletQuery {
    app_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletTopupReq {
    app_id: String,
    customer_email: String,
    credits: i64,
}

pub async fn handle_list_wallets(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<WalletQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
        sqlx::query(
            "SELECT id, app_id, customer_email, balance_credits, updated_at FROM credit_wallets WHERE app_id = $1 ORDER BY updated_at DESC LIMIT 100",
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT cw.id, cw.app_id, cw.customer_email, cw.balance_credits, cw.updated_at
            FROM credit_wallets cw
            JOIN projects p ON p.id = cw.app_id
            WHERE p.builder_id = $1
            ORDER BY cw.updated_at DESC
            LIMIT 100
            "#,
        )
        .bind(builder_id)
        .fetch_all(&state.db)
        .await?
    };
    let wallets: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "appId": r.get::<String, _>("app_id"),
                "customerEmail": r.get::<String, _>("customer_email"),
                "balanceCredits": r.get::<i64, _>("balance_credits"),
                "updatedAt": r.get::<chrono::DateTime<chrono::Utc>, _>("updated_at").to_rfc3339(),
            })
        })
        .collect();
    Ok(Json(json!({ "wallets": wallets })))
}

pub async fn handle_topup_wallet(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<WalletTopupReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    if req.credits <= 0 {
        return Err(AppError::BadRequest("credits harus > 0".into()));
    }
    let id = Uuid::now_v7();
    let balance: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO credit_wallets (id, app_id, customer_email, balance_credits, updated_at)
        VALUES ($1, $2, $3, $4, NOW())
        ON CONFLICT (app_id, customer_email) DO UPDATE
        SET balance_credits = credit_wallets.balance_credits + EXCLUDED.balance_credits,
            updated_at = NOW()
        RETURNING balance_credits
        "#,
    )
    .bind(id)
    .bind(req.app_id.trim())
    .bind(req.customer_email.trim().to_ascii_lowercase())
    .bind(req.credits)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({ "ok": true, "balanceCredits": balance })))
}

pub async fn handle_debit_wallet(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<WalletTopupReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    if req.credits <= 0 {
        return Err(AppError::BadRequest("credits harus > 0".into()));
    }

    let balance: Option<i64> = sqlx::query_scalar(
        r#"
        UPDATE credit_wallets
        SET balance_credits = balance_credits - $3,
            updated_at = NOW()
        WHERE app_id = $1
          AND customer_email = $2
          AND balance_credits >= $3
        RETURNING balance_credits
        "#,
    )
    .bind(req.app_id.trim())
    .bind(req.customer_email.trim().to_ascii_lowercase())
    .bind(req.credits)
    .fetch_optional(&state.db)
    .await?;

    let Some(new_bal) = balance else {
        return Err(AppError::BadRequest("saldo kredit tidak mencukupi atau wallet tidak ditemukan".into()));
    };

    Ok(Json(json!({ "ok": true, "balanceCredits": new_bal })))
}
