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
    services::{
        audit::record_audit_log,
        billing_connectors::constant_time_eq,
        tier_guard::{check_builder_payout_allowed, load_platform_settings},
    },
    state::AppState,
};

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DisbursePayoutReq {
    pub bank_code: Option<String>,
    pub account_holder_name: Option<String>,
    pub account_number: Option<String>,
    pub description: Option<String>,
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

    execute_payout_disbursement(&state, payout_id, req).await
}

pub async fn execute_payout_disbursement(
    state: &AppState,
    payout_id: Uuid,
    req: DisbursePayoutReq,
) -> Result<Json<Value>, AppError> {
    // Atomic claim: transition PENDING -> PROCESSING before calling external disbursement API
    // so concurrent requests cannot double-disburse the same payout.
    let row = sqlx::query(
        r#"
        UPDATE payout_requests
        SET status = 'PROCESSING', updated_at = NOW()
        WHERE id = $1 AND status = 'PENDING'
        RETURNING user_id, destination_type, destination_label, amount_cents, currency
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
            Some(cur_status) => Err(AppError::Conflict(format!(
                "payout sudah berstatus {cur_status}, hanya PENDING yang bisa di-disburse"
            ))),
            None => Err(AppError::NotFound("payout request tidak ditemukan".into())),
        };
    };

    let user_id: String = row.get("user_id");
    let dtype: String = row.get("destination_type");
    let amount_cents: i64 = row.get("amount_cents");
    let currency: String = row.get("currency");

    if let Ok(builder_uuid) = Uuid::parse_str(user_id.trim())
        && let Err(hold_err) = check_builder_payout_allowed(&state.db, builder_uuid).await
    {
        let _ = sqlx::query(
            "UPDATE payout_requests SET status = 'PENDING', updated_at = NOW() WHERE id = $1",
        )
        .bind(payout_id)
        .execute(&state.db)
        .await;
        return Err(hold_err);
    }

    let external_disbursement_id: Option<String>;
    let mut sandbox_simulated = false;
    let mut final_status = "PROCESSING";

    if state.config.sandbox_mode {
        sandbox_simulated = true;
        final_status = "PAID";
        external_disbursement_id = Some(format!("disb_sandbox_{}", Uuid::now_v7()));
    } else if dtype == "usdc" {
        let _ = sqlx::query(
            "UPDATE payout_requests SET status = 'PENDING', updated_at = NOW() WHERE id = $1",
        )
        .bind(payout_id)
        .execute(&state.db)
        .await;
        return Err(AppError::BadRequest(
            "pencairan USDC belum tersedia; tolak permintaan dan arahkan ke Bank Lokal".into(),
        ));
    } else if let Some(xendit_key) = state
        .config
        .platform_xendit_secret_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && (dtype == "bank" || dtype == "bank_local")
    {
        let bank_code = match req
            .bank_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(v) => v,
            None => {
                let _ = sqlx::query(
                    "UPDATE payout_requests SET status = 'PENDING', updated_at = NOW() WHERE id = $1",
                )
                .bind(payout_id)
                .execute(&state.db)
                .await;
                return Err(AppError::BadRequest(
                    "bankCode wajib diisi untuk Xendit disbursement".into(),
                ));
            }
        };
        let holder = match req
            .account_holder_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(v) => v,
            None => {
                let _ = sqlx::query(
                    "UPDATE payout_requests SET status = 'PENDING', updated_at = NOW() WHERE id = $1",
                )
                .bind(payout_id)
                .execute(&state.db)
                .await;
                return Err(AppError::BadRequest("accountHolderName wajib diisi".into()));
            }
        };
        let acct = match req
            .account_number
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(v) => v,
            None => {
                let _ = sqlx::query(
                    "UPDATE payout_requests SET status = 'PENDING', updated_at = NOW() WHERE id = $1",
                )
                .bind(payout_id)
                .execute(&state.db)
                .await;
                return Err(AppError::BadRequest("accountNumber wajib diisi".into()));
            }
        };

        let settings = load_platform_settings(&state.db).await.unwrap_or_default();
        let disb_fee = settings.xendit_fee_schedule.disbursement_fee_idr.max(0);
        let disburse_amount = amount_cents - disb_fee;
        if disburse_amount <= 0 {
            let _ = sqlx::query(
                "UPDATE payout_requests SET status = 'PENDING', updated_at = NOW() WHERE id = $1",
            )
            .bind(payout_id)
            .execute(&state.db)
            .await;
            return Err(AppError::BadRequest(format!(
                "nominal payout harus lebih besar dari biaya transfer Xendit Rp {disb_fee}"
            )));
        }

        let normalized_bank = bank_code.to_ascii_uppercase();
        let channel_code = if normalized_bank.starts_with("ID_") {
            normalized_bank
        } else {
            format!("ID_{normalized_bank}")
        };

        let resp = match state
            .http
            .post("https://api.xendit.co/v2/payouts")
            .header("Idempotency-key", payout_id.to_string())
            .basic_auth(xendit_key, Some(""))
            .json(&json!({
                "reference_id": payout_id.to_string(),
                "channel_code": channel_code,
                "channel_properties": {
                    "account_holder_name": holder,
                    "account_number": acct,
                },
                "amount": disburse_amount,
                "currency": "IDR",
                "description": req.description.as_deref().unwrap_or("Tertaut MoR Payout"),
            }))
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => {
                let _ = sqlx::query(
                    "UPDATE payout_requests SET status = 'PENDING', updated_at = NOW() WHERE id = $1",
                )
                .bind(payout_id)
                .execute(&state.db)
                .await;
                return Err(AppError::Internal(anyhow::anyhow!(
                    "Xendit disbursement error: {e}"
                )));
            }
        };

        if !resp.status().is_success() {
            let st = resp.status();
            let txt = resp.text().await.unwrap_or_default();
            let _ = sqlx::query(
                "UPDATE payout_requests SET status = 'PENDING', updated_at = NOW() WHERE id = $1",
            )
            .bind(payout_id)
            .execute(&state.db)
            .await;
            return Err(AppError::BadRequest(format!(
                "Xendit disbursement failed {st}: {txt}"
            )));
        }
        let body: Value = resp.json().await.unwrap_or_else(|_| json!({}));
        external_disbursement_id = body.get("id").and_then(|v| v.as_str()).map(str::to_string);
    } else {
        let _ = sqlx::query(
            "UPDATE payout_requests SET status = 'PENDING', updated_at = NOW() WHERE id = $1",
        )
        .bind(payout_id)
        .execute(&state.db)
        .await;
        return Err(AppError::Forbidden(
            "PLATFORM_XENDIT_SECRET_KEY diperlukan untuk disbursement bank produksi".into(),
        ));
    }

    sqlx::query(
        "UPDATE payout_requests SET status = $2, external_disbursement_id = $3, updated_at = NOW() WHERE id = $1",
    )
    .bind(payout_id)
    .bind(final_status)
    .bind(external_disbursement_id.as_deref())
    .execute(&state.db)
    .await?;

    sync_reseller_commission_for_payout(&state.db, payout_id, final_status).await;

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
        "status": final_status,
        "externalDisbursementId": external_disbursement_id,
        "sandbox": sandbox_simulated,
    })))
}

pub async fn sync_reseller_commission_for_payout(
    db: &sqlx::PgPool,
    payout_id: Uuid,
    new_status: &str,
) {
    let _ = sqlx::query(
        "UPDATE reseller_commission_entries SET status = $2 WHERE entry_type = 'PAYOUT' AND reference_id = $1",
    )
    .bind(payout_id.to_string())
    .bind(new_status)
    .execute(db)
    .await;
}

fn map_xendit_disbursement_status(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_uppercase().as_str() {
        "SUCCEEDED" | "COMPLETED" | "PAYOUT.SUCCEEDED" | "V3_PAYOUT.SUCCEEDED" => Some("PAID"),
        "FAILED" | "CANCELLED" | "REVERSED" | "PAYOUT.FAILED" | "V3_PAYOUT.FAILED" => {
            Some("FAILED")
        }
        _ => None,
    }
}

pub async fn handle_xendit_disbursement_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, AppError> {
    let expected = state
        .config
        .platform_xendit_webhook_token
        .as_deref()
        .or(state.config.server_api_key.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("webhook token belum dikonfigurasi".into()))?;

    let provided = headers
        .get("x-callback-token")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .unwrap_or("");
    if !constant_time_eq(expected.as_bytes(), provided.as_bytes()) {
        return Err(AppError::Unauthorized("invalid x-callback-token".into()));
    }

    let data = payload.get("data").unwrap_or(&payload);
    let external_id = data
        .get("reference_id")
        .or_else(|| data.get("external_id"))
        .or_else(|| payload.get("external_id"))
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::BadRequest("reference_id/external_id wajib ada".into()))?;
    let payout_id = Uuid::parse_str(external_id)
        .map_err(|_| AppError::BadRequest("reference_id bukan UUID payout yang valid".into()))?;
    let raw_status = data
        .get("status")
        .or_else(|| payload.get("status"))
        .or_else(|| payload.get("event"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let Some(new_status) = map_xendit_disbursement_status(raw_status) else {
        return Ok(Json(
            json!({ "ok": true, "ignored": true, "status": raw_status }),
        ));
    };

    let updated = sqlx::query(
        r#"
        UPDATE payout_requests
        SET status = $2, updated_at = NOW()
        WHERE id = $1 AND status = 'PROCESSING'
        RETURNING user_id, amount_cents, currency
        "#,
    )
    .bind(payout_id)
    .bind(new_status)
    .fetch_optional(&state.db)
    .await?;

    if let Some(row) = updated {
        sync_reseller_commission_for_payout(&state.db, payout_id, new_status).await;
        let user_id: String = row.get("user_id");
        let _ = record_audit_log(
            &state.db,
            "xendit_webhook",
            "disbursement",
            None,
            "payout.reconciled",
            "payout_request",
            &payout_id.to_string(),
            json!({ "userId": user_id, "status": new_status, "xenditStatus": raw_status }),
        )
        .await;
    }

    Ok(Json(
        json!({ "ok": true, "id": payout_id.to_string(), "status": new_status }),
    ))
}

pub async fn run_payout_reconciler(
    db: sqlx::PgPool,
    http: reqwest::Client,
    xendit_secret: Option<String>,
) {
    let Some(secret) = xendit_secret
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    else {
        return;
    };
    let mut ticker = tokio::time::interval(std::time::Duration::from_secs(120));
    loop {
        ticker.tick().await;
        let Ok(rows) = sqlx::query(
            "SELECT id, user_id FROM payout_requests WHERE status = 'PROCESSING' ORDER BY created_at ASC LIMIT 50",
        )
        .fetch_all(&db)
        .await
        else {
            continue;
        };

        for row in rows {
            let payout_id: Uuid = row.get("id");
            let user_id: String = row.get("user_id");
            let url = format!("https://api.xendit.co/v2/payouts?reference_id={payout_id}");
            let Ok(resp) = http.get(&url).basic_auth(&secret, Some("")).send().await else {
                continue;
            };
            if !resp.status().is_success() {
                continue;
            }
            let Ok(body) = resp.json::<Value>().await else {
                continue;
            };
            let item = body
                .get("data")
                .and_then(|v| v.as_array())
                .and_then(|arr| arr.first())
                .or_else(|| body.as_array().and_then(|arr| arr.first()))
                .unwrap_or(&body);
            let raw_status = item.get("status").and_then(|v| v.as_str()).unwrap_or("");
            if let Some(new_status) = map_xendit_disbursement_status(raw_status) {
                let res = sqlx::query(
                    "UPDATE payout_requests SET status = $2, updated_at = NOW() WHERE id = $1 AND status = 'PROCESSING'",
                )
                .bind(payout_id)
                .bind(new_status)
                .execute(&db)
                .await;
                if let Ok(r) = res
                    && r.rows_affected() > 0
                {
                    sync_reseller_commission_for_payout(&db, payout_id, new_status).await;
                    let _ = record_audit_log(
                        &db,
                        "payout_reconciler",
                        "poller",
                        None,
                        "payout.reconciled",
                        "payout_request",
                        &payout_id.to_string(),
                        json!({ "userId": user_id, "status": new_status, "xenditStatus": raw_status }),
                    )
                    .await;
                }
            }
        }
    }
}
