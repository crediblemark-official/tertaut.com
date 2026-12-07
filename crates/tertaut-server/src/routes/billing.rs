use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::builder_uuid_from_session,
    services::{
        billing_connectors::{
            BillingProvider, process_provider_webhook, verify_hmac_sha256_hex,
        },
        email::send_license_delivery_email,
        package_proxy::proxy_package_request,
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

    if let Some(secret) = sqlx::query_scalar::<_, String>(
        "SELECT webhook_secret FROM billing_connectors WHERE provider = $1 AND enabled = TRUE LIMIT 1",
    )
    .bind(provider.as_str())
    .fetch_optional(&state.db)
    .await?
    {
        if !secret.is_empty() {
            if let Some(sig) = headers
                .get("x-tertaut-signature")
                .or_else(|| headers.get("x-webhook-signature"))
                .and_then(|v| v.to_str().ok())
            {
                if !verify_hmac_sha256_hex(&secret, &body, sig) {
                    return Err(AppError::Unauthorized("invalid webhook signature".into()));
                }
            }
        }
    }

    let payload: Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("invalid webhook JSON: {e}")))?;
    let event_id = payload
        .get("id")
        .or_else(|| payload.get("event_id"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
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
    let builder_id = builder_uuid_from_session(&session);
    let rows = sqlx::query(
        "SELECT id, provider, track, enabled, updated_at FROM billing_connectors WHERE builder_id = $1 ORDER BY provider ASC",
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
    let builder_id = builder_uuid_from_session(&session);
    let id = format!("bcn_{}", Uuid::now_v7());
    sqlx::query(
        r#"
        INSERT INTO billing_connectors (id, builder_id, provider, track, webhook_secret, api_key, enabled)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (builder_id, provider) DO UPDATE
        SET webhook_secret = EXCLUDED.webhook_secret,
            api_key = EXCLUDED.api_key,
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

pub async fn handle_package_proxy(
    State(state): State<AppState>,
    Path((ecosystem, app_id, subpath)): Path<(String, String, String)>,
    headers: HeaderMap,
) -> Result<axum::response::Response, AppError> {
    proxy_package_request(&state.db, &state.http, &app_id, &ecosystem, &subpath, &headers).await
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
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query(
        "SELECT id, app_id, ecosystem, upstream_url, required_feature, enabled FROM package_proxy_upstreams ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(&state.db)
    .await?;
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
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpsertProxyUpstreamReq>,
) -> Result<Json<Value>, AppError> {
    let eco = req.ecosystem.trim().to_ascii_lowercase();
    if !matches!(eco.as_str(), "npm" | "composer" | "cargo" | "docker" | "github") {
        return Err(AppError::BadRequest(format!("unsupported ecosystem: {eco}")));
    }
    let id = format!("pxy_{}", Uuid::now_v7());
    sqlx::query(
        r#"
        INSERT INTO package_proxy_upstreams (id, app_id, ecosystem, upstream_url, upstream_token, required_feature, enabled)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (app_id, ecosystem) DO UPDATE
        SET upstream_url = EXCLUDED.upstream_url,
            upstream_token = EXCLUDED.upstream_token,
            required_feature = EXCLUDED.required_feature,
            enabled = EXCLUDED.enabled
        "#,
    )
    .bind(&id)
    .bind(req.app_id.trim())
    .bind(&eco)
    .bind(req.upstream_url.trim())
    .bind(req.upstream_token.as_deref().unwrap_or("").trim())
    .bind(&req.required_feature)
    .bind(req.enabled.unwrap_or(true))
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "saved": true, "appId": req.app_id, "ecosystem": eco })))
}

pub async fn handle_get_account_plan(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let user_id = builder_uuid_from_session(&session).to_string();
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
        "SELECT COUNT(*) FROM activations WHERE status = 'ACTIVE'",
    )
    .fetch_one(&state.db)
    .await?;
    let total_products: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM products")
        .fetch_one(&state.db)
        .await?;

    Ok(Json(json!({
        "planTier": tier,
        "status": status,
        "billingProvider": billing_provider,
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
    let user_id = builder_uuid_from_session(&session).to_string();
    let normalized = match req.plan_tier.trim().to_ascii_lowercase().as_str() {
        "free" => "free",
        "indie_pro" | "pro" | "indie" => "indie_pro",
        "scale" => "scale",
        "enterprise" => "enterprise",
        other => return Err(AppError::BadRequest(format!("unsupported plan tier: {other}"))),
    };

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
        "status": "active"
    })))
}

pub async fn handle_list_billing_ledger(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query(
        r#"
        SELECT id, app_id, provider, track, event_type, customer_email, gross_amount_cents, fee_cents, net_amount_cents, currency, license_key, created_at
        FROM billing_ledger_entries
        ORDER BY created_at DESC
        LIMIT 100
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    let entries: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "appId": r.get::<String, _>("app_id"),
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
