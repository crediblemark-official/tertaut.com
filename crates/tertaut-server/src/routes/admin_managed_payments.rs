use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, post},
};
use better_auth::integrations::axum::CurrentSession;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;

use crate::{
    auth::AppAuthSchema, error::AppError, routes::admin::assert_admin,
    services::audit::record_audit_log, state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminMpListQuery {
    pub mode: Option<String>,
    pub status: Option<String>,
}

async fn handle_admin_list_managed_payments(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Query(q): Query<AdminMpListQuery>,
) -> Result<Json<Value>, AppError> {
    let _ = assert_admin(&state, &session)?;
    let mode_filter = q.mode.as_deref().map(|s| s.trim().to_ascii_lowercase());
    let status_filter = q.status.as_deref().map(|s| s.trim().to_ascii_uppercase());

    let rows = sqlx::query(
        r#"
        SELECT mp.id, mp.builder_id, b.email AS builder_email, b.name AS builder_name,
               mp.order_id, mp.customer_email, mp.amount_cents, mp.fee_cents, mp.net_amount_cents,
               mp.currency, mp.mode, mp.status, mp.held, mp.held_reason, mp.held_at, mp.created_at
        FROM managed_payments mp
        LEFT JOIN builders b ON b.id = mp.builder_id
        ORDER BY mp.created_at DESC
        LIMIT 150
        "#,
    )
    .fetch_all(&state.db)
    .await?;

    let items: Vec<Value> = rows
        .into_iter()
        .filter(|r| {
            let md: String = r.get("mode");
            let st: String = r.get("status");
            if let Some(ref m) = mode_filter
                && !m.is_empty()
                && md != *m
            {
                return false;
            }
            if let Some(ref s) = status_filter
                && !s.is_empty()
                && st != *s
            {
                return false;
            }
            true
        })
        .map(|r| {
            let st: String = r.get("status");
            json!({
                "paymentId": r.get::<String, _>("id"),
                "builderId": r.get::<uuid::Uuid, _>("builder_id").to_string(),
                "builderEmail": r.get::<Option<String>, _>("builder_email"),
                "builderName": r.get::<Option<String>, _>("builder_name"),
                "orderId": r.get::<Option<String>, _>("order_id"),
                "customerEmail": r.get::<Option<String>, _>("customer_email"),
                "amount": r.get::<i64, _>("amount_cents"),
                "fee": r.get::<i64, _>("fee_cents"),
                "netAmount": r.get::<i64, _>("net_amount_cents"),
                "currency": r.get::<String, _>("currency"),
                "mode": r.get::<String, _>("mode"),
                "status": st.to_ascii_lowercase(),
                "held": r.get::<bool, _>("held"),
                "heldReason": r.get::<Option<String>, _>("held_reason"),
                "heldAt": r.get::<Option<DateTime<Utc>>, _>("held_at").map(|d| d.to_rfc3339()),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "payments": items })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoldReq {
    pub reason: Option<String>,
}

async fn handle_admin_hold_managed_payment(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Path(payment_id): Path<String>,
    Json(req): Json<HoldReq>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;
    let reason = req
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Compliance / dispute review");

    let res = sqlx::query(
        "UPDATE managed_payments SET held = TRUE, held_reason = $2, held_at = NOW() WHERE id = $1 AND status = 'PAID'",
    )
    .bind(&payment_id)
    .bind(reason)
    .execute(&state.db)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::BadRequest(
            "transaksi tidak ditemukan atau belum berstatus PAID".into(),
        ));
    }

    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        None,
        "admin.managed_payment.hold",
        "managed_payment",
        &payment_id,
        json!({ "reason": reason }),
    )
    .await?;

    Ok(Json(
        json!({ "ok": true, "paymentId": payment_id, "held": true }),
    ))
}

async fn handle_admin_release_managed_payment(
    State(state): State<AppState>,
    session: CurrentSession<AppAuthSchema>,
    Path(payment_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let admin_email = assert_admin(&state, &session)?;

    let res = sqlx::query(
        "UPDATE managed_payments SET held = FALSE, held_reason = NULL, held_at = NULL WHERE id = $1 AND held = TRUE",
    )
    .bind(&payment_id)
    .execute(&state.db)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::BadRequest(
            "transaksi tidak ditemukan atau tidak sedang ditahan".into(),
        ));
    }

    record_audit_log(
        &state.db,
        "admin",
        &admin_email,
        None,
        "admin.managed_payment.release",
        "managed_payment",
        &payment_id,
        json!({}),
    )
    .await?;

    Ok(Json(
        json!({ "ok": true, "paymentId": payment_id, "held": false }),
    ))
}

pub fn admin_managed_payment_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/admin/managed-payments",
            get(handle_admin_list_managed_payments),
        )
        .route(
            "/v1/admin/managed-payments/{payment_id}/hold",
            post(handle_admin_hold_managed_payment),
        )
        .route(
            "/v1/admin/managed-payments/{payment_id}/release",
            post(handle_admin_release_managed_payment),
        )
}
