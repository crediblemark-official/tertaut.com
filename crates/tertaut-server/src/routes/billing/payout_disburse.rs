use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    error::AppError,
    services::{audit::record_audit_log, billing_connectors::constant_time_eq},
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisbursePayoutReq {
    bank_code: Option<String>,
    account_holder_name: Option<String>,
    account_number: Option<String>,
    description: Option<String>,
}

pub async fn handle_disburse_payout(
    State(state): State<AppState>,
    Path(payout_id): Path<Uuid>,
    headers: HeaderMap,
    Json(req): Json<DisbursePayoutReq>,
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

    let row = sqlx::query(
        "SELECT user_id, destination_type, destination_label, amount_cents, currency, status FROM payout_requests WHERE id = $1 LIMIT 1",
    )
    .bind(payout_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("payout request tidak ditemukan".into()))?;

    let cur_status: String = row.get("status");
    if cur_status != "PENDING" {
        return Err(AppError::Conflict(format!(
            "payout sudah berstatus {cur_status}, hanya PENDING yang bisa di-disburse"
        )));
    }

    let user_id: String = row.get("user_id");
    let dtype: String = row.get("destination_type");
    let amount_cents: i64 = row.get("amount_cents");
    let currency: String = row.get("currency");

    let external_disbursement_id: Option<String>;
    let mut sandbox_simulated = false;

    if let Some(xendit_key) = state
        .config
        .platform_xendit_secret_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && dtype == "bank"
    {
        let bank_code = req
            .bank_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                AppError::BadRequest("bankCode wajib diisi untuk Xendit disbursement".into())
            })?;
        let holder = req
            .account_holder_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::BadRequest("accountHolderName wajib diisi".into()))?;
        let acct = req
            .account_number
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::BadRequest("accountNumber wajib diisi".into()))?;

        let resp = state
            .http
            .post("https://api.xendit.co/disbursements")
            .basic_auth(xendit_key, Some(""))
            .json(&json!({
                "external_id": payout_id.to_string(),
                "amount": amount_cents,
                "bank_code": bank_code,
                "account_holder_name": holder,
                "account_number": acct,
                "description": req.description.as_deref().unwrap_or("Tertaut MoR Payout"),
            }))
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Xendit disbursement error: {e}")))?;

        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "Xendit disbursement failed {st}: {txt}"
            )));
        }
        let body: Value = resp.json().await.unwrap_or_else(|_| json!({}));
        external_disbursement_id = body.get("id").and_then(|v| v.as_str()).map(str::to_string);
    } else if state.config.sandbox_mode {
        sandbox_simulated = true;
        external_disbursement_id = Some(format!("disb_sandbox_{}", Uuid::now_v7()));
    } else {
        return Err(AppError::Forbidden(
            "PLATFORM_XENDIT_SECRET_KEY diperlukan untuk disbursement bank produksi".into(),
        ));
    }

    sqlx::query("UPDATE payout_requests SET status = 'PROCESSING' WHERE id = $1")
        .bind(payout_id)
        .execute(&state.db)
        .await?;

    let _ = record_audit_log(
        &state.db,
        "platform_admin",
        "api_key",
        None,
        "payout.disbursed",
        "payout_request",
        &payout_id.to_string(),
        json!({
            "userId": user_id,
            "amountCents": amount_cents,
            "currency": currency,
            "destinationType": dtype,
            "externalDisbursementId": external_disbursement_id,
            "sandbox": sandbox_simulated,
        }),
    )
    .await;

    Ok(Json(json!({
        "ok": true,
        "id": payout_id.to_string(),
        "status": "PROCESSING",
        "externalDisbursementId": external_disbursement_id,
        "sandbox": sandbox_simulated,
    })))
}
