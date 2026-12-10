use std::net::SocketAddr;

use axum::{
    Extension, Json,
    extract::{ConnectInfo, Path, Query, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use tertaut_core::UsageMeterBatch;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id},
    security::resolve_client_ip,
    services::{
        licensing::{
            ActivateRequest, FloatingHeartbeatRequest, FloatingReleaseRequest, activate_license,
            airgap_exchange, ensure_product_signing_key, floating_heartbeat, floating_release,
            sync_metering_batch,
        },
        outbound_webhooks::dispatch_outbound_event,
        tier_guard::{check_activation_quota, enforce_feature_tier, resolve_app_owner_tier},
    },
    state::AppState,
};

pub async fn handle_activate(
    State(state): State<AppState>,
    peer: Option<Extension<ConnectInfo<SocketAddr>>>,
    headers: HeaderMap,
    Json(req): Json<ActivateRequest>,
) -> Result<Json<Value>, AppError> {
    let ip = resolve_client_ip(peer.map(|Extension(c)| c.0), &headers);
    let resp = activate_license(&state.db, req, ip).await?;
    dispatch_outbound_event(
        state.db.clone(),
        state.http.clone(),
        resp.app_id.clone(),
        "license.activated".into(),
        json!({ "licenseId": resp.license_id }),
    );
    Ok(Json(
        serde_json::to_value(resp).map_err(anyhow::Error::from)?,
    ))
}

pub async fn handle_floating_heartbeat(
    State(state): State<AppState>,
    peer: Option<Extension<ConnectInfo<SocketAddr>>>,
    headers: HeaderMap,
    Json(req): Json<FloatingHeartbeatRequest>,
) -> Result<Json<Value>, AppError> {
    let app_id: Option<String> =
        sqlx::query_scalar("SELECT app_id FROM licenses WHERE license_key = $1 LIMIT 1")
            .bind(req.license_key.trim())
            .fetch_optional(&state.db)
            .await?;

    if let Some(aid) = &app_id {
        let tier = resolve_app_owner_tier(&state.db, aid).await?;
        enforce_feature_tier(tier, "floating")?;
        if req.lease_key.is_none() {
            check_activation_quota(&state.db, aid, tier).await?;
        }
    }

    let ip = resolve_client_ip(peer.map(|Extension(c)| c.0), &headers);
    let resp = floating_heartbeat(&state.db, req, ip).await?;
    Ok(Json(
        serde_json::to_value(resp).map_err(anyhow::Error::from)?,
    ))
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
    format: Option<tertaut_core::LeaseFormat>,
}

pub async fn handle_airgap_exchange(
    State(state): State<AppState>,
    Json(req): Json<AirGapExchangeReq>,
) -> Result<Json<Value>, AppError> {
    let challenge = tertaut_core::AirGapChallenge::decode_token(&req.challenge_token)?;
    let app_id: Option<String> =
        sqlx::query_scalar("SELECT app_id FROM licenses WHERE license_key = $1 LIMIT 1")
            .bind(challenge.license_key.trim())
            .fetch_optional(&state.db)
            .await?;
    if let Some(aid) = &app_id {
        let tier = resolve_app_owner_tier(&state.db, aid).await?;
        enforce_feature_tier(tier, "airgap")?;
    }

    let response_token = airgap_exchange(&state.db, &req.challenge_token, req.format).await?;
    Ok(Json(json!({ "responseToken": response_token })))
}

pub async fn handle_metering_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(batch): Json<UsageMeterBatch>,
) -> Result<Json<Value>, AppError> {
    let key = headers
        .get("x-tertaut-license-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let synced = sync_metering_batch(&state.db, batch, key).await?;
    Ok(Json(json!({ "ok": true, "syncedEvents": synced })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeteringSummaryQuery {
    app_id: Option<String>,
}

pub async fn handle_metering_summary(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<MeteringSummaryQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
        sqlx::query(
            r#"
            SELECT u.metric_key, SUM(u.delta)::BIGINT AS total_usage, COUNT(*)::BIGINT AS event_count
            FROM usage_metering_records u
            WHERE u.app_id = $1
            GROUP BY u.metric_key
            ORDER BY total_usage DESC
            "#,
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT u.metric_key, SUM(u.delta)::BIGINT AS total_usage, COUNT(*)::BIGINT AS event_count
            FROM usage_metering_records u
            JOIN projects p ON p.id = u.app_id
            WHERE p.builder_id = $1
            GROUP BY u.metric_key
            ORDER BY total_usage DESC
            "#,
        )
        .bind(builder_id)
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
