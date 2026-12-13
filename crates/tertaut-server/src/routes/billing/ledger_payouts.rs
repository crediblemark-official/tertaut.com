use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::resolve_workspace_access,
    services::{
        audit::record_audit_log, billing_connectors::constant_time_eq,
        tier_guard::check_builder_payout_allowed,
    },
    state::AppState,
};

pub async fn handle_list_billing_ledger(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_finance() {
        return Err(AppError::Forbidden(
            "akses ledger memerlukan peran owner, admin, atau finance".into(),
        ));
    }
    let builder_id = access.builder_id;
    let rows = sqlx::query(
        r#"
        SELECT ble.id, ble.app_id, p.name AS product_name, ble.provider, ble.track, ble.event_type,
               ble.customer_email, ble.gross_amount_cents, ble.fee_cents, ble.net_amount_cents,
               ble.currency, ble.license_key, ble.is_test, ble.created_at
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1
        ORDER BY ble.created_at DESC
        LIMIT 100
        "#,
    )
    .bind(builder_id)
    .fetch_all(&state.db)
    .await?;

    let entries: Vec<Value> = rows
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
                "isTest": r.get::<bool, _>("is_test"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "entries": entries })))
}

pub async fn handle_get_payouts(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_finance() {
        return Err(AppError::Forbidden(
            "akses payout memerlukan peran owner, admin, atau finance".into(),
        ));
    }
    let builder_id = access.builder_id;
    let user_id = builder_id.to_string();

    let settled_licensing: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(ble.net_amount_cents), 0)::BIGINT
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1 AND ble.is_test = FALSE AND (ble.created_at <= NOW() - INTERVAL '1 day' OR ble.net_amount_cents < 0)
        "#,
    )
    .bind(builder_id)
    .fetch_one(&state.db)
    .await?;

    let settled_mp: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(net_amount_cents), 0)::BIGINT
        FROM managed_payments
        WHERE builder_id = $1 AND source_app_id IS NULL AND mode = 'live' AND status = 'PAID' AND held = FALSE AND paid_at <= NOW() - INTERVAL '1 day'
        "#,
    )
    .bind(builder_id)
    .fetch_one(&state.db)
    .await?;
    let settled_cents = settled_licensing + settled_mp;

    let pending_licensing: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(ble.net_amount_cents), 0)::BIGINT
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1 AND ble.is_test = FALSE AND ble.net_amount_cents > 0 AND ble.created_at > NOW() - INTERVAL '1 day'
        "#,
    )
    .bind(builder_id)
    .fetch_one(&state.db)
    .await?;

    let pending_mp: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(net_amount_cents), 0)::BIGINT
        FROM managed_payments
        WHERE builder_id = $1 AND source_app_id IS NULL AND mode = 'live' AND status = 'PAID' AND held = FALSE AND paid_at > NOW() - INTERVAL '1 day'
        "#,
    )
    .bind(builder_id)
    .fetch_one(&state.db)
    .await?;
    let pending_cents = pending_licensing + pending_mp;

    let withdrawn_cents: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount_cents), 0)::BIGINT FROM payout_requests WHERE user_id = $1 AND status IN ('PENDING', 'PROCESSING', 'PAID')",
    )
    .bind(&user_id)
    .fetch_one(&state.db)
    .await?;

    let rows = sqlx::query(
        "SELECT id, destination_type, destination_label, amount_cents, currency, status, created_at FROM payout_requests WHERE user_id = $1 ORDER BY created_at DESC LIMIT 50",
    )
    .bind(&user_id)
    .fetch_all(&state.db)
    .await?;

    let payouts: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "destinationType": r.get::<String, _>("destination_type"),
                "destinationLabel": r.get::<String, _>("destination_label"),
                "amountCents": r.get::<i64, _>("amount_cents"),
                "currency": r.get::<String, _>("currency"),
                "status": r.get::<String, _>("status"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({
        "availableCents": (settled_cents - withdrawn_cents).max(0),
        "pendingSettlementCents": pending_cents.max(0),
        "withdrawnCents": withdrawn_cents,
        "payouts": payouts
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequestPayoutReq {
    destination_type: String,
    destination_label: String,
    amount_cents: i64,
    currency: Option<String>,
}

pub async fn handle_request_payout(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<RequestPayoutReq>,
) -> Result<Json<Value>, AppError> {
    if req.amount_cents <= 0 || req.destination_label.trim().is_empty() {
        return Err(AppError::BadRequest(
            "nominal dan tujuan payout wajib diisi".into(),
        ));
    }
    let dtype = match req.destination_type.trim().to_ascii_lowercase().as_str() {
        "bank_local" => "bank_local".to_string(),
        "usdc" => {
            return Err(AppError::BadRequest(
                "pencairan melalui USDC belum tersedia saat ini; gunakan Transfer Bank Lokal (IDR)"
                    .into(),
            ));
        }
        other => {
            return Err(AppError::BadRequest(format!(
                "unsupported destinationType: {other}"
            )));
        }
    };
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_finance() {
        return Err(AppError::Forbidden(
            "hanya owner, admin, atau finance yang dapat mengajukan pencairan".into(),
        ));
    }
    let builder_id = access.builder_id;
    let settings = check_builder_payout_allowed(&state.db, builder_id).await?;
    let currency_preview =
        req.currency
            .as_deref()
            .unwrap_or(if dtype == "usdc" { "USDC" } else { "IDR" });
    if currency_preview.eq_ignore_ascii_case("IDR") && req.amount_cents < settings.min_payout_idr {
        return Err(AppError::BadRequest(format!(
            "nominal penarikan minimal Rp {} (diminta Rp {})",
            settings.min_payout_idr, req.amount_cents
        )));
    }
    let user_id = builder_id.to_string();

    let mut tx = state.db.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&user_id)
        .execute(&mut *tx)
        .await?;

    let settled_licensing: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(ble.net_amount_cents), 0)::BIGINT
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1 AND ble.is_test = FALSE AND (ble.created_at <= NOW() - INTERVAL '1 day' OR ble.net_amount_cents < 0)
        "#,
    )
    .bind(builder_id)
    .fetch_one(&mut *tx)
    .await?;

    let settled_mp: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(net_amount_cents), 0)::BIGINT
        FROM managed_payments
        WHERE builder_id = $1 AND source_app_id IS NULL AND mode = 'live' AND status = 'PAID' AND held = FALSE AND paid_at <= NOW() - INTERVAL '1 day'
        "#,
    )
    .bind(builder_id)
    .fetch_one(&mut *tx)
    .await?;
    let settled_cents = settled_licensing + settled_mp;

    let withdrawn_cents: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(amount_cents), 0)::BIGINT FROM payout_requests WHERE user_id = $1 AND status IN ('PENDING', 'PROCESSING', 'PAID')",
    )
    .bind(&user_id)
    .fetch_one(&mut *tx)
    .await?;

    let available = (settled_cents - withdrawn_cents).max(0);
    if req.amount_cents > available {
        return Err(AppError::BadRequest(format!(
            "saldo tersedia tidak mencukupi (diminta {}, tersedia {})",
            req.amount_cents, available
        )));
    }

    let id = Uuid::now_v7();
    let currency = req.currency.unwrap_or_else(|| {
        if dtype == "usdc" {
            "USDC".into()
        } else {
            "IDR".into()
        }
    });

    sqlx::query(
        "INSERT INTO payout_requests (id, user_id, destination_type, destination_label, amount_cents, currency, status) VALUES ($1, $2, $3, $4, $5, $6, 'PENDING')",
    )
    .bind(id)
    .bind(&user_id)
    .bind(&dtype)
    .bind(req.destination_label.trim())
    .bind(req.amount_cents)
    .bind(&currency)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(Json(json!({ "id": id.to_string(), "status": "PENDING" })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePayoutStatusReq {
    status: String,
    reference: Option<String>,
}

pub async fn handle_update_payout_status(
    State(state): State<AppState>,
    Path(payout_id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<UpdatePayoutStatusReq>,
) -> Result<Json<Value>, AppError> {
    let expected = state
        .config
        .server_api_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("TERTAUT_API_KEY belum dikonfigurasi".into()))?;

    let provided = headers
        .get("x-tertaut-api-key")
        .and_then(|v| v.to_str().ok())
        .or_else(|| {
            headers
                .get("authorization")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
        })
        .map(str::trim)
        .unwrap_or("");

    if !constant_time_eq(expected.as_bytes(), provided.as_bytes()) {
        return Err(AppError::Unauthorized("invalid TERTAUT_API_KEY".into()));
    }

    let normalized_status = match req.status.trim().to_ascii_uppercase().as_str() {
        "PENDING" => "PENDING",
        "PROCESSING" => "PROCESSING",
        "PAID" => "PAID",
        "REJECTED" => "REJECTED",
        other => {
            return Err(AppError::BadRequest(format!(
                "invalid payout status: {other}"
            )));
        }
    };

    let updated = sqlx::query(
        "UPDATE payout_requests SET status = $2 WHERE id = $1 RETURNING user_id, amount_cents, currency",
    )
    .bind(payout_id)
    .bind(normalized_status)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("payout request tidak ditemukan".into()))?;

    super::payout_disburse::sync_reseller_commission_for_payout(
        &state.db,
        payout_id,
        normalized_status,
    )
    .await;

    let user_id: String = updated.get("user_id");
    let _ = record_audit_log(
        &state.db,
        "platform_admin",
        "api_key",
        None,
        "payout.status_updated",
        "payout_request",
        &payout_id.to_string(),
        json!({
            "userId": user_id,
            "status": normalized_status,
            "reference": req.reference,
        }),
    )
    .await;

    Ok(Json(json!({
        "ok": true,
        "id": payout_id.to_string(),
        "status": normalized_status,
    })))
}
