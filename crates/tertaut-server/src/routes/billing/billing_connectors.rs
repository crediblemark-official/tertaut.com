use axum::{
    Json,
    extract::{Path, State},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema, error::AppError, routes::products::resolve_workspace_access,
    services::billing_connectors::BillingProvider, state::AppState,
};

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
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_finance() {
        return Err(AppError::Forbidden(
            "akses konektor pembayaran memerlukan peran owner, admin, atau finance".into(),
        ));
    }
    let builder_id = access.builder_id;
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
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_finance() {
        return Err(AppError::Forbidden(
            "akses konektor pembayaran memerlukan peran owner, admin, atau finance".into(),
        ));
    }
    let builder_id = access.builder_id;
    let existing_secret: Option<String> = sqlx::query_scalar(
        "SELECT webhook_secret FROM billing_connectors WHERE builder_id = $1 AND provider = $2 LIMIT 1",
    )
    .bind(builder_id)
    .bind(provider.as_str())
    .fetch_optional(&state.db)
    .await?;

    if req.webhook_secret.trim().is_empty()
        && existing_secret
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .is_empty()
    {
        return Err(AppError::BadRequest(
            "webhookSecret wajib diisi dan tidak boleh kosong".into(),
        ));
    }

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

    Ok(Json(
        json!({ "saved": true, "provider": provider.as_str(), "track": provider.track() }),
    ))
}

pub async fn handle_delete_billing_connector(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(provider_str): Path<String>,
) -> Result<Json<Value>, AppError> {
    let provider = BillingProvider::parse(&provider_str)?;
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_finance() {
        return Err(AppError::Forbidden(
            "akses konektor pembayaran memerlukan peran owner, admin, atau finance".into(),
        ));
    }
    let builder_id = access.builder_id;
    let res = sqlx::query("DELETE FROM billing_connectors WHERE builder_id = $1 AND provider = $2")
        .bind(builder_id)
        .bind(provider.as_str())
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "konektor billing tidak ditemukan".into(),
        ));
    }
    Ok(Json(
        json!({ "deleted": true, "provider": provider.as_str() }),
    ))
}
