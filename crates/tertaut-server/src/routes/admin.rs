use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, patch, post},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::billing::payout_disburse::{DisbursePayoutReq, execute_payout_disbursement},
    services::{audit::record_audit_log, tier_guard::PlanTier},
    state::AppState,
};

const VALID_PLAN_TIERS: &[&str] = &["free", "starter", "indie_pro", "scale", "enterprise"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RejectPayoutReq {
    pub reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBuilderPlanReq {
    pub plan_tier: String,
}

/// Pure RBAC check: requires non-empty `ADMIN_EMAILS`, `email_verified == true`,
/// and a case-insensitive exact match against `admin_emails`.
pub fn is_admin_email(
    admin_emails: &[String],
    email: Option<&str>,
    email_verified: bool,
) -> bool {
    if admin_emails.is_empty() || !email_verified {
        return false;
    }
    let Some(normalized) = email.map(|e| e.trim().to_ascii_lowercase()).filter(|e| !e.is_empty())
    else {
        return false;
    };
    admin_emails.iter().any(|allowed| allowed.trim().eq_ignore_ascii_case(&normalized))
}

fn extract_session_email(session: &CurrentSession<AppAuthSchema>) -> (Option<String>, bool) {
    let email_verified = session
        .user
        .email_verified
        .typed()
        .ok()
        .copied()
        .unwrap_or(false);
    let email = session.user.email.typed().ok().and_then(|o| o.clone());
    (email, email_verified)
}

pub(crate) fn assert_admin(
    state: &AppState,
    session: &CurrentSession<AppAuthSchema>,
) -> Result<String, AppError> {
    let (email, email_verified) = extract_session_email(session);
    if !is_admin_email(&state.config.admin_emails, email.as_deref(), email_verified) {
        return Err(AppError::Forbidden(
            "akses ditolak: hanya operator admin terverifikasi yang diizinkan".into(),
        ));
    }
    Ok(email.unwrap_or_default().trim().to_ascii_lowercase())
}

async fn handle_admin_me(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
) -> Json<Value> {
    let (email, email_verified) = extract_session_email(&session);
    let is_admin = is_admin_email(&state.config.admin_emails, email.as_deref(), email_verified);
    Json(json!({
        "isAdmin": is_admin,
        "email": if is_admin { email } else { None },
        "sandboxMode": state.config.sandbox_mode,
    }))
}

async fn handle_admin_overview(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
) -> Result<Json<Value>, AppError> {
    assert_admin(&state, &session)?;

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

    Ok(Json(json!({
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
    })))
}

async fn handle_admin_list_payouts(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
) -> Result<Json<Value>, AppError> {
    assert_admin(&state, &session)?;

    let rows = sqlx::query(
        r#"
        SELECT
            pr.id,
            pr.user_id,
            pr.destination_type,
            pr.destination_label,
            pr.amount_cents,
            pr.currency,
            pr.status,
            pr.external_disbursement_id,
            pr.created_at,
            pr.updated_at,
            b.email AS builder_email,
            b.name AS builder_name
        FROM payout_requests pr
        LEFT JOIN builders b ON b.id::text = pr.user_id
        ORDER BY
            CASE pr.status WHEN 'PENDING' THEN 0 WHEN 'PROCESSING' THEN 1 ELSE 2 END,
            pr.created_at DESC
        LIMIT 100
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    let payouts: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "userId": r.get::<String, _>("user_id"),
                "builderEmail": r.get::<Option<String>, _>("builder_email"),
                "builderName": r.get::<Option<String>, _>("builder_name"),
                "destinationType": r.get::<String, _>("destination_type"),
                "destinationLabel": r.get::<String, _>("destination_label"),
                "amountCents": r.get::<i64, _>("amount_cents"),
                "currency": r.get::<String, _>("currency"),
                "status": r.get::<String, _>("status"),
                "externalDisbursementId": r.get::<Option<String>, _>("external_disbursement_id"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
                "updatedAt": r.get::<chrono::DateTime<chrono::Utc>, _>("updated_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "payouts": payouts })))
}

async fn handle_admin_disburse_payout(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Path(payout_id): Path<Uuid>,
    req: Option<Json<DisbursePayoutReq>>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;
    let payload = req.map(|Json(v)| v).unwrap_or_default();
    let res = execute_payout_disbursement(&state, payout_id, payload).await?;

    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        None,
        "admin.payout.disburse",
        "payout_request",
        &payout_id.to_string(),
        json!({ "via": "admin_panel" }),
    )
    .await?;

    Ok(res)
}

async fn handle_admin_reject_payout(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Path(payout_id): Path<Uuid>,
    Json(req): Json<RejectPayoutReq>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;

    let row = sqlx::query(
        r#"
        UPDATE payout_requests
        SET status = 'REJECTED', updated_at = NOW()
        WHERE id = $1 AND status = 'PENDING'
        RETURNING user_id, amount_cents, currency
        "#,
    )
    .bind(payout_id)
    .fetch_optional(&state.db)
    .await?;

    let Some(row) = row else {
        let existing_status: Option<String> =
            sqlx::query_scalar("SELECT status FROM payout_requests WHERE id = $1 LIMIT 1")
                .bind(payout_id)
                .fetch_optional(&state.db)
                .await?;
        return match existing_status {
            Some(status) => Err(AppError::Conflict(format!(
                "payout sudah berstatus {status}, hanya PENDING yang bisa ditolak"
            ))),
            None => Err(AppError::NotFound("payout request tidak ditemukan".into())),
        };
    };

    let reason = req
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Ditolak oleh operator admin");

    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        None,
        "admin.payout.reject",
        "payout_request",
        &payout_id.to_string(),
        json!({
            "userId": row.get::<String, _>("user_id"),
            "amountCents": row.get::<i64, _>("amount_cents"),
            "currency": row.get::<String, _>("currency"),
            "reason": reason,
        }),
    )
    .await?;

    Ok(Json(json!({
        "ok": true,
        "payoutId": payout_id.to_string(),
        "status": "REJECTED",
        "reason": reason,
    })))
}

async fn handle_admin_list_builders(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
) -> Result<Json<Value>, AppError> {
    assert_admin(&state, &session)?;

    let rows = sqlx::query(
        r#"
        SELECT
            b.id,
            b.email,
            b.name,
            b.account_status,
            b.suspended_reason,
            b.created_at,
            COALESCE(vs.plan_tier, 'free') AS plan_tier,
            COALESCE(vs.status, 'active') AS plan_status,
            COUNT(DISTINCT p.id) AS products_count,
            COUNT(DISTINCT CASE WHEN l.status = 'ACTIVE' THEN l.id END) AS active_licenses_count,
            COUNT(DISTINCT a.id) AS total_activations
        FROM builders b
        LEFT JOIN vendor_subscriptions vs ON vs.user_id = b.id::text
        LEFT JOIN projects p ON p.builder_id = b.id
        LEFT JOIN licenses l ON l.app_id = p.id
        LEFT JOIN activations a ON a.license_id = l.id
        GROUP BY b.id, b.email, b.name, b.account_status, b.suspended_reason, b.created_at, vs.plan_tier, vs.status
        ORDER BY b.created_at DESC
        LIMIT 100
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    let builders: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            let tier_str: String = r.get("plan_tier");
            let max_act = PlanTier::from_str_or_default(Some(&tier_str)).max_active_activations();
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "email": r.get::<String, _>("email"),
                "name": r.get::<String, _>("name"),
                "accountStatus": r.get::<String, _>("account_status"),
                "suspendedReason": r.get::<Option<String>, _>("suspended_reason"),
                "planTier": tier_str,
                "planStatus": r.get::<String, _>("plan_status"),
                "productsCount": r.get::<i64, _>("products_count"),
                "activeLicensesCount": r.get::<i64, _>("active_licenses_count"),
                "totalActivations": r.get::<i64, _>("total_activations"),
                "planMaxActivations": max_act,
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "builders": builders })))
}

async fn handle_admin_update_builder_plan(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Path(builder_id): Path<Uuid>,
    Json(req): Json<UpdateBuilderPlanReq>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;
    let tier = req.plan_tier.trim().to_ascii_lowercase();
    if !VALID_PLAN_TIERS.contains(&tier.as_str()) {
        return Err(AppError::BadRequest(format!(
            "planTier tidak valid: {tier}. Pilih salah satu: free, starter, indie_pro, scale, enterprise"
        )));
    }

    let exists: Option<String> =
        sqlx::query_scalar("SELECT email FROM builders WHERE id = $1 LIMIT 1")
            .bind(builder_id)
            .fetch_optional(&state.db)
            .await?;
    let Some(builder_email) = exists else {
        return Err(AppError::NotFound("builder tidak ditemukan".into()));
    };

    sqlx::query(
        r#"
        INSERT INTO vendor_subscriptions (user_id, plan_tier, status, billing_provider, updated_at)
        VALUES ($1, $2, 'active', 'admin_override', NOW())
        ON CONFLICT (user_id) DO UPDATE
        SET plan_tier = EXCLUDED.plan_tier,
            status = 'active',
            billing_provider = 'admin_override',
            updated_at = NOW()
        "#,
    )
    .bind(builder_id.to_string())
    .bind(&tier)
    .execute(&state.db)
    .await?;

    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        None,
        "admin.builder.plan_override",
        "builder",
        &builder_id.to_string(),
        json!({ "builderEmail": builder_email, "planTier": tier }),
    )
    .await?;

    Ok(Json(json!({
        "ok": true,
        "builderId": builder_id.to_string(),
        "planTier": tier,
    })))
}

pub fn admin_routes() -> Router<AppState> {
    Router::new()
        .route("/v1/admin/me", get(handle_admin_me))
        .route("/v1/admin/overview", get(handle_admin_overview))
        .route("/v1/admin/payouts", get(handle_admin_list_payouts))
        .route("/v1/admin/payouts/{payout_id}/disburse", post(handle_admin_disburse_payout))
        .route("/v1/admin/payouts/{payout_id}/reject", post(handle_admin_reject_payout))
        .route("/v1/admin/builders", get(handle_admin_list_builders))
        .route("/v1/admin/builders/{builder_id}/plan", patch(handle_admin_update_builder_plan))
        .merge(super::admin_business::admin_business_routes())
        .merge(super::admin_extended::admin_extended_routes())
}

#[cfg(test)]
mod tests {
    use super::is_admin_email;

    #[test]
    fn denies_when_allowlist_empty() {
        assert!(!is_admin_email(&[], Some("admin@tertaut.com"), true));
    }

    #[test]
    fn denies_when_email_not_verified() {
        let allowlist = vec!["admin@tertaut.com".to_string()];
        assert!(!is_admin_email(&allowlist, Some("admin@tertaut.com"), false));
    }

    #[test]
    fn denies_when_email_missing_or_not_listed() {
        let allowlist = vec!["admin@tertaut.com".to_string()];
        assert!(!is_admin_email(&allowlist, None, true));
        assert!(!is_admin_email(&allowlist, Some("user@tertaut.com"), true));
    }

    #[test]
    fn allows_verified_case_insensitive_match() {
        let allowlist = vec!["ops@tertaut.com".to_string(), "admin@tertaut.com".to_string()];
        assert!(is_admin_email(&allowlist, Some("  ADMIN@tertaut.com "), true));
    }
}
