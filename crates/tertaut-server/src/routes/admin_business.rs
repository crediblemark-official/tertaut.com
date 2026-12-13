use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, patch, post},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::admin::assert_admin;
use crate::{
    auth::AppAuthSchema,
    error::AppError,
    services::{
        audit::record_audit_log,
        tier_guard::{XenditFeeSchedule, load_platform_settings},
    },
    state::AppState,
};

const VALID_ACCOUNT_STATUSES: &[&str] = &["ACTIVE", "UNDER_REVIEW", "SUSPENDED"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListTransactionsQuery {
    pub q: Option<String>,
    pub track: Option<String>,
    pub days: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefundTransactionReq {
    pub reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBuilderModerationReq {
    pub account_status: String,
    pub reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePlatformSettingsReq {
    pub mor_fee_bps: Option<i64>,
    pub min_payout_idr: Option<i64>,
    pub auto_hold_flagged_payout: Option<bool>,
    pub xendit_fee_schedule: Option<XenditFeeSchedule>,
}

async fn handle_admin_list_transactions(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Query(query): Query<ListTransactionsQuery>,
) -> Result<Json<Value>, AppError> {
    assert_admin(&state, &session)?;
    let search = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s.to_ascii_lowercase()));
    let track = query
        .track
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("ALL"))
        .map(str::to_ascii_lowercase);

    let days = query.days.filter(|&d| d > 0 && d <= 3650);

    let rows = sqlx::query(
        r#"
        SELECT
            ble.id, ble.app_id, COALESCE(p.name, ble.app_id) AS product_name,
            ble.provider, ble.track, ble.event_type, ble.customer_email,
            ble.gross_amount_cents, ble.fee_cents, ble.net_amount_cents,
            ble.currency, ble.license_key, ble.external_event_id,
            ble.refunded_at, ble.refund_reason, ble.created_at
        FROM billing_ledger_entries ble
        LEFT JOIN projects p ON p.id = ble.app_id
        WHERE ($1::TEXT IS NULL OR LOWER(ble.track) = $1)
          AND (
            $2::TEXT IS NULL
            OR LOWER(COALESCE(ble.customer_email, '')) LIKE $2
            OR LOWER(COALESCE(ble.license_key, '')) LIKE $2
            OR LOWER(ble.app_id) LIKE $2
            OR LOWER(ble.provider) LIKE $2
          )
          AND ($3::INT IS NULL OR ble.created_at >= NOW() - make_interval(days => $3))
        ORDER BY ble.created_at DESC
        LIMIT 100
        "#,
    )
    .bind(track.as_deref())
    .bind(search.as_deref())
    .bind(days)
    .fetch_all(&state.db)
    .await?;

    let transactions: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "appId": r.get::<String, _>("app_id"),
                "productName": r.get::<String, _>("product_name"),
                "provider": r.get::<String, _>("provider"),
                "track": r.get::<String, _>("track"),
                "eventType": r.get::<String, _>("event_type"),
                "customerEmail": r.get::<Option<String>, _>("customer_email"),
                "grossAmountCents": r.get::<i64, _>("gross_amount_cents"),
                "feeCents": r.get::<i64, _>("fee_cents"),
                "netAmountCents": r.get::<i64, _>("net_amount_cents"),
                "currency": r.get::<String, _>("currency"),
                "licenseKey": r.get::<Option<String>, _>("license_key"),
                "externalEventId": r.get::<Option<String>, _>("external_event_id"),
                "refundedAt": r.get::<Option<chrono::DateTime<chrono::Utc>>, _>("refunded_at").map(|d| d.to_rfc3339()),
                "refundReason": r.get::<Option<String>, _>("refund_reason"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "transactions": transactions })))
}

async fn handle_admin_refund_transaction(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Path(ledger_id): Path<Uuid>,
    Json(req): Json<RefundTransactionReq>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;
    let reason = req
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Admin refund sync");

    let mut tx = state.db.begin().await?;
    let row = sqlx::query(
        r#"
        SELECT app_id, license_key, customer_email, external_event_id, refunded_at
        FROM billing_ledger_entries
        WHERE id = $1
        LIMIT 1
        "#,
    )
    .bind(ledger_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("transaksi ledger tidak ditemukan".into()))?;

    let refunded_at: Option<chrono::DateTime<chrono::Utc>> = row.get("refunded_at");
    if refunded_at.is_some() {
        return Err(AppError::BadRequest(
            "transaksi sudah berstatus refund".into(),
        ));
    }

    let app_id: String = row.get("app_id");
    let license_key: Option<String> = row.get("license_key");
    let customer_email: Option<String> = row.get("customer_email");
    let external_event_id: Option<String> = row.get("external_event_id");

    sqlx::query(
        "UPDATE billing_ledger_entries SET refunded_at = NOW(), refund_reason = $2 WHERE id = $1",
    )
    .bind(ledger_id)
    .bind(reason)
    .execute(&mut *tx)
    .await?;

    let mut revoked_licenses = 0u64;
    if let Some(lk) = license_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let res = sqlx::query(
            "UPDATE licenses SET status = 'REVOKED' WHERE app_id = $1 AND license_key = $2 AND status <> 'REVOKED'",
        )
        .bind(&app_id)
        .bind(lk)
        .execute(&mut *tx)
        .await?;
        revoked_licenses = res.rows_affected();
    }

    if let Some(email) = customer_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let source_ref = external_event_id.as_deref().unwrap_or("");
        let ledger_str = ledger_id.to_string();
        let _ = sqlx::query(
            r#"
            UPDATE customer_entitlements ce
            SET status = 'REVOKED'
            FROM customers c
            WHERE ce.customer_id = c.id
              AND ce.app_id = $1
              AND LOWER(c.email) = LOWER($2)
              AND (ce.source_id = $3 OR ce.source_id = $4)
            "#,
        )
        .bind(&app_id)
        .bind(email)
        .bind(&ledger_str)
        .bind(source_ref)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        Some(&app_id),
        "admin.transaction.refund",
        "ledger",
        &ledger_id.to_string(),
        json!({
            "reason": reason,
            "licenseKey": license_key,
            "revokedLicenses": revoked_licenses,
        }),
    )
    .await?;

    Ok(Json(json!({
        "ok": true,
        "ledgerId": ledger_id.to_string(),
        "revokedLicenses": revoked_licenses,
    })))
}

async fn handle_admin_moderate_builder(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Path(builder_id): Path<Uuid>,
    Json(req): Json<UpdateBuilderModerationReq>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;
    let status = req.account_status.trim().to_ascii_uppercase();
    if !VALID_ACCOUNT_STATUSES.contains(&status.as_str()) {
        return Err(AppError::BadRequest(format!(
            "accountStatus tidak valid: {status}. Pilih: ACTIVE, UNDER_REVIEW, SUSPENDED"
        )));
    }
    let reason = if status == "ACTIVE" {
        None
    } else {
        req.reason
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
    };

    let email: Option<String> = sqlx::query_scalar(
        "UPDATE builders SET account_status = $2, suspended_reason = $3 WHERE id = $1 RETURNING email",
    )
    .bind(builder_id)
    .bind(&status)
    .bind(reason.as_deref())
    .fetch_optional(&state.db)
    .await?;

    let Some(builder_email) = email else {
        return Err(AppError::NotFound("builder tidak ditemukan".into()));
    };

    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        None,
        "admin.builder.moderation",
        "builder",
        &builder_id.to_string(),
        json!({
            "builderEmail": builder_email,
            "accountStatus": status,
            "reason": reason,
        }),
    )
    .await?;

    Ok(Json(json!({
        "ok": true,
        "builderId": builder_id.to_string(),
        "accountStatus": status,
        "reason": reason,
    })))
}

async fn load_platform_settings_json(db: &sqlx::PgPool) -> Result<Value, AppError> {
    let cfg = load_platform_settings(db).await?;
    Ok(serde_json::to_value(cfg).map_err(anyhow::Error::from)?)
}

async fn handle_admin_get_settings(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
) -> Result<Json<Value>, AppError> {
    assert_admin(&state, &session)?;
    let settings = load_platform_settings_json(&state.db).await?;
    Ok(Json(json!({ "settings": settings })))
}

async fn handle_admin_update_settings(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Json(req): Json<UpdatePlatformSettingsReq>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;

    if let Some(bps) = req.mor_fee_bps {
        if !(0..=5000).contains(&bps) {
            return Err(AppError::BadRequest(
                "morFeeBps harus antara 0 sampai 5000 (0% - 50%)".into(),
            ));
        }
        sqlx::query(
            "INSERT INTO platform_settings (key, value, updated_at) VALUES ('mor_fee_bps', $1, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()",
        )
        .bind(json!(bps))
        .execute(&state.db)
        .await?;
    }

    if let Some(min_idr) = req.min_payout_idr {
        if min_idr < 0 {
            return Err(AppError::BadRequest(
                "minPayoutIdr tidak boleh negatif".into(),
            ));
        }
        sqlx::query(
            "INSERT INTO platform_settings (key, value, updated_at) VALUES ('min_payout_idr', $1, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()",
        )
        .bind(json!(min_idr))
        .execute(&state.db)
        .await?;
    }

    if let Some(hold) = req.auto_hold_flagged_payout {
        sqlx::query(
            "INSERT INTO platform_settings (key, value, updated_at) VALUES ('auto_hold_flagged_payout', $1, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()",
        )
        .bind(json!(hold))
        .execute(&state.db)
        .await?;
    }

    if let Some(ref sched) = req.xendit_fee_schedule {
        for (name, r) in [
            ("qris", &sched.qris),
            ("va", &sched.va),
            ("ewallet", &sched.ewallet),
            ("retail", &sched.retail),
            ("card", &sched.card),
        ] {
            if !(0..=2000).contains(&r.mdr_bps)
                || !(0..=5000).contains(&r.vat_bps)
                || r.fixed_fee_idr < 0
                || r.processing_fee_idr < 0
                || r.min_amount_idr < 0
            {
                return Err(AppError::BadRequest(format!(
                    "aturan biaya channel {name} tidak valid"
                )));
            }
        }
        if sched.disbursement_fee_idr < 0 {
            return Err(AppError::BadRequest(
                "disbursementFeeIdr tidak boleh negatif".into(),
            ));
        }
        sqlx::query(
            "INSERT INTO platform_settings (key, value, updated_at) VALUES ('xendit_fee_schedule', $1, NOW()) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW()",
        )
        .bind(json!(sched))
        .execute(&state.db)
        .await?;
    }

    let settings = load_platform_settings_json(&state.db).await?;
    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        None,
        "admin.settings.update",
        "platform_settings",
        "global",
        settings.clone(),
    )
    .await?;

    Ok(Json(json!({ "ok": true, "settings": settings })))
}

pub fn admin_business_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/admin/transactions",
            get(handle_admin_list_transactions),
        )
        .route(
            "/v1/admin/transactions/{ledger_id}/refund",
            post(handle_admin_refund_transaction),
        )
        .route(
            "/v1/admin/builders/{builder_id}/moderation",
            patch(handle_admin_moderate_builder),
        )
        .route(
            "/v1/admin/settings",
            get(handle_admin_get_settings).patch(handle_admin_update_settings),
        )
}
