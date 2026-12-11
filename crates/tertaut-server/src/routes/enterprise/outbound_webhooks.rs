use axum::{
    Json,
    extract::{Path, Query, State},
};
use better_auth::integrations::axum::CurrentSession;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::releases::AppFilterQuery;
use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id, resolve_workspace_access},
    services::{
        outbound_webhooks::deliver_single_webhook_test, package_proxy::validate_safe_external_url,
    },
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutboundWebhookReq {
    app_id: String,
    target_url: String,
    event_filter: Option<String>,
    secret: Option<String>,
}

pub async fn handle_list_outbound_webhooks(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AppFilterQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
        sqlx::query(
            "SELECT id, app_id, target_url, event_filter, enabled, created_at FROM outbound_webhooks WHERE app_id = $1 ORDER BY created_at DESC LIMIT 50",
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT ow.id, ow.app_id, ow.target_url, ow.event_filter, ow.enabled, ow.created_at
            FROM outbound_webhooks ow
            JOIN projects p ON p.id = ow.app_id
            WHERE p.builder_id = $1
            ORDER BY ow.created_at DESC
            LIMIT 50
            "#,
        )
        .bind(builder_id)
        .fetch_all(&state.db)
        .await?
    };

    let webhooks: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "appId": r.get::<String, _>("app_id"),
                "targetUrl": r.get::<String, _>("target_url"),
                "eventFilter": r.get::<String, _>("event_filter"),
                "enabled": r.get::<bool, _>("enabled"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();
    Ok(Json(json!({ "webhooks": webhooks })))
}

pub async fn handle_create_outbound_webhook(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<OutboundWebhookReq>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pengaturan webhook memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    let safe_url = validate_safe_external_url(&req.target_url).await?;

    let id = Uuid::now_v7();
    let secret = req
        .secret
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("whsec_{}", Uuid::new_v4().simple()));

    sqlx::query(
        "INSERT INTO outbound_webhooks (id, app_id, target_url, event_filter, secret, enabled) VALUES ($1, $2, $3, $4, $5, TRUE)",
    )
    .bind(id)
    .bind(req.app_id.trim())
    .bind(safe_url.as_str())
    .bind(req.event_filter.as_deref().unwrap_or("*"))
    .bind(&secret)
    .execute(&state.db)
    .await?;

    Ok(Json(
        json!({ "id": id.to_string(), "secret": secret, "created": true }),
    ))
}

pub async fn handle_delete_outbound_webhook(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(webhook_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "penghapusan webhook memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
    let res = sqlx::query(
        r#"
        DELETE FROM outbound_webhooks ow
        USING projects p
        WHERE ow.app_id = p.id AND ow.id = $1 AND p.builder_id = $2
        "#,
    )
    .bind(webhook_id)
    .bind(builder_id)
    .execute(&state.db)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "outbound webhook tidak ditemukan".into(),
        ));
    }
    Ok(Json(json!({ "deleted": true })))
}

pub async fn handle_list_outbound_webhook_deliveries(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AppFilterQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
        sqlx::query(
            "SELECT id, webhook_id, app_id, event_type, status, attempts, response_code, last_error, created_at FROM outbound_webhook_deliveries WHERE app_id = $1 ORDER BY created_at DESC LIMIT 50",
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT d.id, d.webhook_id, d.app_id, d.event_type, d.status, d.attempts, d.response_code, d.last_error, d.created_at
            FROM outbound_webhook_deliveries d
            JOIN projects p ON p.id = d.app_id
            WHERE p.builder_id = $1
            ORDER BY d.created_at DESC
            LIMIT 50
            "#,
        )
        .bind(builder_id)
        .fetch_all(&state.db)
        .await?
    };

    let deliveries: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "webhookId": r.get::<Uuid, _>("webhook_id").to_string(),
                "appId": r.get::<String, _>("app_id"),
                "eventType": r.get::<String, _>("event_type"),
                "status": r.get::<String, _>("status"),
                "attempts": r.get::<i32, _>("attempts"),
                "responseCode": r.get::<Option<i32>, _>("response_code"),
                "lastError": r.get::<Option<String>, _>("last_error"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();
    Ok(Json(json!({ "deliveries": deliveries })))
}

pub async fn handle_test_outbound_webhook(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(webhook_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pengujian webhook memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
    let app_id: String = sqlx::query_scalar(
        "SELECT ow.app_id FROM outbound_webhooks ow JOIN projects p ON p.id = ow.app_id WHERE ow.id = $1 AND p.builder_id = $2 LIMIT 1",
    )
    .bind(webhook_id)
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("outbound webhook tidak ditemukan".into()))?;

    let (status, response_code, last_error) =
        deliver_single_webhook_test(&state.db, &state.http, webhook_id, &app_id).await?;

    Ok(Json(json!({
        "status": status,
        "responseCode": response_code,
        "lastError": last_error,
    })))
}
