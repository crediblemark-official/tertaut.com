use axum::{
    Json,
    extract::{Path, Query, State},
    http::HeaderMap,
};
use serde::Deserialize;
use serde_json::{Value, json};
use tertaut_core::UsageMeterBatch;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    services::{
        licensing::{
            ActivateRequest, FloatingHeartbeatRequest, FloatingReleaseRequest, activate_license,
            airgap_exchange, ensure_product_signing_key, floating_heartbeat, floating_release,
            sync_metering_batch,
        },
        tier_guard::{PlanTier, enforce_feature_tier},
    },
    state::AppState,
};
use better_auth::integrations::axum::CurrentSession;
use sqlx::Row;

pub async fn handle_activate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ActivateRequest>,
) -> Result<Json<Value>, AppError> {
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or(s).trim().to_string());
    let resp = activate_license(&state.db, req, ip).await?;
    Ok(Json(serde_json::to_value(resp).map_err(anyhow::Error::from)?))
}

pub async fn handle_floating_heartbeat(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<FloatingHeartbeatRequest>,
) -> Result<Json<Value>, AppError> {
    let tier = PlanTier::from_str_or_default(
        headers.get("x-tertaut-tier").and_then(|v| v.to_str().ok()),
    );
    enforce_feature_tier(tier, "floating")?;
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or(s).trim().to_string());
    let resp = floating_heartbeat(&state.db, req, ip).await?;
    Ok(Json(serde_json::to_value(resp).map_err(anyhow::Error::from)?))
}

pub async fn handle_floating_release(
    State(state): State<AppState>,
    Json(req): Json<FloatingReleaseRequest>,
) -> Result<Json<Value>, AppError> {
    let released = floating_release(&state.db, req).await?;
    Ok(Json(json!({ "released": released })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AirGapExchangeReq {
    challenge_token: String,
    plan_tier: Option<String>,
}

pub async fn handle_airgap_exchange(
    State(state): State<AppState>,
    Json(req): Json<AirGapExchangeReq>,
) -> Result<Json<Value>, AppError> {
    let tier = PlanTier::from_str_or_default(req.plan_tier.as_deref());
    enforce_feature_tier(tier, "airgap")?;
    let response_token = airgap_exchange(&state.db, &req.challenge_token).await?;
    Ok(Json(json!({ "responseToken": response_token })))
}

pub async fn handle_metering_sync(
    State(state): State<AppState>,
    Json(batch): Json<UsageMeterBatch>,
) -> Result<Json<Value>, AppError> {
    let synced = sync_metering_batch(&state.db, batch).await?;
    Ok(Json(json!({ "ok": true, "syncedEvents": synced })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeteringSummaryQuery {
    app_id: Option<String>,
}

pub async fn handle_metering_summary(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<MeteringSummaryQuery>,
) -> Result<Json<Value>, AppError> {
    let rows = if let Some(aid) = q.app_id {
        sqlx::query(
            "SELECT metric_key, SUM(delta)::BIGINT AS total_usage, COUNT(*)::BIGINT AS event_count FROM usage_metering_records WHERE app_id = $1 GROUP BY metric_key ORDER BY total_usage DESC",
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            "SELECT metric_key, SUM(delta)::BIGINT AS total_usage, COUNT(*)::BIGINT AS event_count FROM usage_metering_records GROUP BY metric_key ORDER BY total_usage DESC",
        )
        .fetch_all(&state.db)
        .await?
    };

    let metrics: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "metricKey": r.get::<String, _>("metric_key"),
                "totalUsage": r.get::<i64, _>("total_usage"),
                "eventCount": r.get::<i64, _>("event_count"),
            })
        })
        .collect();

    Ok(Json(json!({ "metrics": metrics })))
}

pub async fn handle_get_public_key(
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let (_, public_key_b64) = ensure_product_signing_key(&state.db, &app_id).await?;
    Ok(Json(json!({
        "appId": app_id,
        "algorithm": "Ed25519",
        "publicKeyB64": public_key_b64
    })))
}
