use axum::{
    Json,
    extract::{Query, State},
};
use better_auth::integrations::axum::CurrentSession;
use serde_json::{Value, json};

use super::releases::AppFilterQuery;
use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id},
    state::AppState,
};

pub async fn handle_analytics_summary(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AppFilterQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let app_filter = q.app_id.as_deref().filter(|s| !s.trim().is_empty());
    if let Some(aid) = app_filter {
        assert_product_owner(&state.db, builder_id, aid).await?;
    }

    let mtr_idr: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(ble.net_amount_cents), 0)::BIGINT
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1
          AND ($2::TEXT IS NULL OR ble.app_id = $2)
          AND ble.currency = 'IDR'
          AND ble.created_at >= NOW() - INTERVAL '30 days'
        "#,
    )
    .bind(builder_id)
    .bind(app_filter)
    .fetch_one(&state.db)
    .await?;

    let mtr_usd: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(ble.net_amount_cents), 0)::BIGINT
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1
          AND ($2::TEXT IS NULL OR ble.app_id = $2)
          AND ble.currency = 'USD'
          AND ble.created_at >= NOW() - INTERVAL '30 days'
        "#,
    )
    .bind(builder_id)
    .bind(app_filter)
    .fetch_one(&state.db)
    .await?;

    let active_activations: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM license_activations la
        JOIN licenses l ON l.id = la.license_id
        JOIN projects p ON p.id = l.app_id
        WHERE p.builder_id = $1
          AND ($2::TEXT IS NULL OR l.app_id = $2)
          AND l.status = 'ACTIVE'
        "#,
    )
    .bind(builder_id)
    .bind(app_filter)
    .fetch_one(&state.db)
    .await?;

    let active_licenses: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM licenses l
        JOIN projects p ON p.id = l.app_id
        WHERE p.builder_id = $1
          AND ($2::TEXT IS NULL OR l.app_id = $2)
          AND l.status = 'ACTIVE'
        "#,
    )
    .bind(builder_id)
    .bind(app_filter)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({
        "mtrIdr30d": mtr_idr,
        "mtrUsdCents30d": mtr_usd,
        "activeActivations": active_activations,
        "activeLicenses": active_licenses,
    })))
}
