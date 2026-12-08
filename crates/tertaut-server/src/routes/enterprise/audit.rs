use axum::{
    Json,
    extract::{Query, State},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id},
    services::audit::{list_audit_logs_for_builder, verify_audit_chain},
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditQuery {
    app_id: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

pub async fn handle_audit_logs(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AuditQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
    }
    let logs = list_audit_logs_for_builder(
        &state.db,
        builder_id,
        q.app_id.as_deref().filter(|s| !s.trim().is_empty()),
        q.limit.unwrap_or(50),
        q.offset.unwrap_or(0),
    )
    .await?;
    Ok(Json(json!({ "logs": logs })))
}

pub async fn handle_verify_audit_chain(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let result = verify_audit_chain(&state.db).await?;
    Ok(Json(result))
}
