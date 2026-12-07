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
        package_proxy::proxy_package_request,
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
