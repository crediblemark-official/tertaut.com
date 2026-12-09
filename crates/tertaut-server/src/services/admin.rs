use serde_json::{Value, json};
use sqlx::Row;

use crate::{error::AppError, state::AppState};

pub async fn fetch_admin_overview(state: &AppState) -> Result<Value, AppError> {
    let builders_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM builders")
        .fetch_one(&state.db)
        .await?;
    let products_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects")
        .fetch_one(&state.db)
        .await?;
    let active_licenses_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM licenses WHERE status = 'ACTIVE'")
            .fetch_one(&state.db)
            .await?;

    let payout_row = sqlx::query(
        r#"
        SELECT COUNT(*) AS cnt, COALESCE(SUM(amount_cents), 0)::BIGINT AS total_cents
        FROM payout_requests
        WHERE status = 'PENDING'
        "#,
    )
    .fetch_one(&state.db)
    .await?;

    let ledger_row = sqlx::query(
        r#"
        SELECT
            COALESCE(SUM(CASE WHEN refunded_at IS NULL THEN gross_amount_cents ELSE 0 END), 0)::BIGINT AS gross_cents,
            COALESCE(SUM(CASE WHEN refunded_at IS NULL THEN fee_cents ELSE 0 END), 0)::BIGINT AS fee_cents,
            COALESCE(SUM(CASE WHEN refunded_at IS NULL THEN net_amount_cents ELSE 0 END), 0)::BIGINT AS net_cents,
            COUNT(*) FILTER (WHERE refunded_at IS NOT NULL) AS refunded_count
        FROM billing_ledger_entries
        "#,
    )
    .fetch_one(&state.db)
    .await?;

    let audit_rows = sqlx::query(
        r#"
        SELECT id, actor_type, actor_id, app_id, action, resource_type, resource_id, metadata, created_at
        FROM immutable_audit_logs
        ORDER BY created_at DESC
        LIMIT 30
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    let audit_logs: Vec<Value> = audit_rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "actorType": r.get::<String, _>("actor_type"),
                "actorId": r.get::<String, _>("actor_id"),
                "appId": r.get::<Option<String>, _>("app_id"),
                "action": r.get::<String, _>("action"),
                "resourceType": r.get::<String, _>("resource_type"),
                "resourceId": r.get::<String, _>("resource_id"),
                "metadata": r.get::<Value, _>("metadata"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(json!({
        "buildersCount": builders_count,
        "productsCount": products_count,
        "activeLicensesCount": active_licenses_count,
        "pendingPayoutsCount": payout_row.get::<i64, _>("cnt"),
        "pendingPayoutsCents": payout_row.get::<i64, _>("total_cents"),
        "totalGrossCents": ledger_row.get::<i64, _>("gross_cents"),
        "totalPlatformFeeCents": ledger_row.get::<i64, _>("fee_cents"),
        "totalNetBuilderCents": ledger_row.get::<i64, _>("net_cents"),
        "refundedCount": ledger_row.get::<i64, _>("refunded_count"),
        "sandboxMode": state.config.sandbox_mode,
        "auditLogs": audit_logs,
    }))
}
