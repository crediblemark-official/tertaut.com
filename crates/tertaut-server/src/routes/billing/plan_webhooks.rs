use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::resolve_builder_id,
    services::{
        audit::record_audit_log,
        billing_connectors::{BillingProvider, verify_provider_webhook_signature},
    },
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulatePlanCheckoutReq {
    plan_tier: String,
    method: Option<String>,
    qr_id: Option<String>,
    reference_id: Option<String>,
    amount_idr: Option<i64>,
    retail_outlet: Option<String>,
    payment_code: Option<String>,
}

pub async fn handle_simulate_account_plan_checkout(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<SimulatePlanCheckoutReq>,
) -> Result<Json<Value>, AppError> {
    if !state.config.sandbox_mode {
        return Err(AppError::Forbidden(
            "simulasi pembayaran hanya aktif pada TERTAUT_SANDBOX_MODE".into(),
        ));
    }
    let _builder_id = resolve_builder_id(&state.db, &session).await?;
    let normalized = match req.plan_tier.trim().to_ascii_lowercase().as_str() {
        "starter" => "starter",
        "indie_pro" | "pro" | "indie" => "indie_pro",
        "scale" => "scale",
        "enterprise" => "enterprise",
        other => {
            return Err(AppError::BadRequest(format!(
                "unsupported planTier: {other}"
            )));
        }
    };

    let xendit_key = state
        .config
        .platform_xendit_secret_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            AppError::BadRequest(
                "PLATFORM_XENDIT_SECRET_KEY belum dikonfigurasi untuk simulasi Xendit Sandbox"
                    .into(),
            )
        })?;

    let method = req
        .method
        .as_deref()
        .unwrap_or(
            if req.qr_id.as_deref().is_some_and(|s| !s.trim().is_empty()) {
                "qris"
            } else {
                "va"
            },
        )
        .trim()
        .to_ascii_lowercase();

    match method.as_str() {
        "qris" => {
            let qr_id = req
                .qr_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    AppError::BadRequest("qrId wajib diisi untuk simulasi QRIS".into())
                })?;
            let resp = state
                .http
                .post(format!(
                    "https://api.xendit.co/qr_codes/{qr_id}/payments/simulate"
                ))
                .header("api-version", "2022-07-31")
                .basic_auth(xendit_key, Some(""))
                .json(&json!({}))
                .send()
                .await
                .map_err(|e| {
                    AppError::Internal(anyhow::anyhow!("Xendit QRIS simulate failed: {e}"))
                })?;
            if !resp.status().is_success() {
                let st = resp.status();
                let txt = resp.text().await.unwrap_or_default();
                return Err(AppError::BadRequest(format!(
                    "Xendit QRIS simulate error {st}: {txt}"
                )));
            }
        }
        "va" => {
            let ext_id = req
                .reference_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    AppError::BadRequest("referenceId wajib diisi untuk simulasi VA".into())
                })?;
            let amount = req.amount_idr.unwrap_or(0);
            if amount <= 0 {
                return Err(AppError::BadRequest(
                    "amountIdr wajib > 0 untuk simulasi VA".into(),
                ));
            }
            let resp = state
                .http
                .post(format!(
                    "https://api.xendit.co/callback_virtual_accounts/external_id={ext_id}/simulate_payment"
                ))
                .basic_auth(xendit_key, Some(""))
                .json(&json!({ "amount": amount }))
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Xendit VA simulate failed: {e}")))?;
            if !resp.status().is_success() {
                let st = resp.status();
                let txt = resp.text().await.unwrap_or_default();
                return Err(AppError::BadRequest(format!(
                    "Xendit VA simulate error {st}: {txt}"
                )));
            }
        }
        "otc" => {
            let outlet = req
                .retail_outlet
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    AppError::BadRequest("retailOutlet wajib diisi untuk simulasi OTC".into())
                })?;
            let code = req
                .payment_code
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| {
                    AppError::BadRequest("paymentCode wajib diisi untuk simulasi OTC".into())
                })?;
            let amount = req.amount_idr.unwrap_or(0);
            if amount <= 0 {
                return Err(AppError::BadRequest(
                    "amountIdr wajib > 0 untuk simulasi OTC".into(),
                ));
            }
            let resp = state
                .http
                .post("https://api.xendit.co/fixed_payment_code/simulate_payment")
                .basic_auth(xendit_key, Some(""))
                .json(&json!({
                    "retail_outlet_name": outlet,
                    "payment_code": code,
                    "transfer_amount": amount,
                }))
                .send()
                .await
                .map_err(|e| {
                    AppError::Internal(anyhow::anyhow!("Xendit OTC simulate failed: {e}"))
                })?;
            if !resp.status().is_success() {
                let st = resp.status();
                let txt = resp.text().await.unwrap_or_default();
                return Err(AppError::BadRequest(format!(
                    "Xendit OTC simulate error {st}: {txt}"
                )));
            }
        }
        _ => {
            return Err(AppError::BadRequest(
                "Untuk E-Wallet, Kartu, dan Akulaku, selesaikan simulasi melalui halaman checkout / aplikasi Xendit Sandbox; webhook akan mengaktifkan paket otomatis."
                    .into(),
            ));
        }
    }

    Ok(Json(json!({
        "ok": true,
        "paid": false,
        "awaitingWebhook": true,
        "sandbox": true,
        "planTier": normalized,
        "message": "Simulasi dikirim ke Xendit Sandbox. Menunggu webhook konfirmasi ke /v1/webhooks/platform/xendit..."
    })))
}

pub async fn handle_platform_subscription_webhook(
    State(state): State<AppState>,
    Path(provider_str): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, AppError> {
    let provider = BillingProvider::parse(&provider_str)?;
    let configured_secret = match provider {
        BillingProvider::Polar => state
            .config
            .polar_webhook_secret
            .as_deref()
            .or(state.config.server_api_key.as_deref()),
        _ => state.config.server_api_key.as_deref(),
    };
    let Some(secret) = configured_secret.map(str::trim).filter(|s| !s.is_empty()) else {
        return Err(AppError::Unauthorized(
            "POLAR_WEBHOOK_SECRET / TERTAUT_API_KEY belum dikonfigurasi untuk verifikasi webhook"
                .into(),
        ));
    };

    let payload: Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("invalid webhook JSON: {e}")))?;

    if !verify_provider_webhook_signature(provider, secret, &headers, &body, &payload) {
        return Err(AppError::Unauthorized(
            "invalid platform webhook signature".into(),
        ));
    }

    let event_type = payload
        .get("type")
        .or_else(|| payload.get("event"))
        .or_else(|| payload.get("status"))
        .and_then(|v| v.as_str())
        .unwrap_or("subscription.active")
        .to_ascii_lowercase();

    // Parse Xendit external_id / reference_id format: sub:<userId>:<planTier>:<uuid> or chk:<txId>
    let mut ext_user_id: Option<String> = None;
    let mut ext_plan_tier: Option<String> = None;
    let mut chk_tx_id: Option<String> = payload
        .pointer("/data/metadata/checkoutTransactionId")
        .or_else(|| payload.pointer("/metadata/checkoutTransactionId"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let ref_str = payload
        .get("external_id")
        .or_else(|| payload.get("reference_id"))
        .or_else(|| payload.pointer("/data/reference_id"))
        .or_else(|| payload.pointer("/data/external_id"))
        .and_then(|v| v.as_str());
    if let Some(ext_id) = ref_str {
        if let Some(tx_id) = ext_id.strip_prefix("chk:") {
            chk_tx_id = Some(tx_id.to_string());
        } else {
            let parts: Vec<&str> = ext_id.split(':').collect();
            if parts.len() >= 3 && parts[0] == "sub" {
                ext_user_id = Some(parts[1].to_string());
                ext_plan_tier = Some(parts[2].to_string());
            }
        }
    }

    if let Some(tx_id) = chk_tx_id {
        let is_paid_event = !event_type.contains("fail")
            && !event_type.contains("cancel")
            && !event_type.contains("expire")
            && !event_type.contains("refund")
            && (provider != BillingProvider::Polar
                || event_type == "order.paid"
                || event_type == "checkout.updated"
                || payload.pointer("/data/status").and_then(|v| v.as_str()) == Some("succeeded"));
        if !is_paid_event {
            return Ok(Json(
                json!({ "ok": true, "ignored": true, "event": event_type, "transactionId": tx_id }),
            ));
        }
        let ext_ref = payload
            .pointer("/data/id")
            .or_else(|| payload.get("id"))
            .and_then(|v| v.as_str());
        let res = super::checkout_complete::settle_live_checkout_session(
            &state,
            &tx_id,
            provider.as_str(),
            ext_ref,
        )
        .await?;
        return Ok(Json(res));
    }

    let user_id_opt = payload
        .pointer("/data/metadata/userId")
        .or_else(|| payload.pointer("/metadata/userId"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .or(ext_user_id);

    let email_opt = payload
        .pointer("/data/customer/email")
        .or_else(|| payload.pointer("/data/email"))
        .or_else(|| payload.get("customer_email"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| s.contains('@'));

    let resolved_user_id = if let Some(uid) = user_id_opt {
        uid
    } else if let Some(email) = email_opt.as_deref() {
        let bid: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM builders WHERE LOWER(email) = $1 LIMIT 1")
                .bind(email)
                .fetch_optional(&state.db)
                .await?;
        bid.map(|u| u.to_string()).ok_or_else(|| {
            AppError::NotFound("builder untuk email langganan tidak ditemukan".into())
        })?
    } else {
        return Err(AppError::BadRequest(
            "payload webhook langganan wajib menyertakan metadata.userId atau customer email"
                .into(),
        ));
    };

    let ext_sub_id = payload
        .pointer("/data/subscription_id")
        .or_else(|| payload.pointer("/data/id"))
        .or_else(|| payload.get("id"))
        .and_then(|v| v.as_str())
        .map(str::to_string);

    let is_ignored_meta = event_type.starts_with("product.")
        || event_type.starts_with("benefit.")
        || event_type.starts_with("benefit_grant.")
        || event_type.starts_with("discount.")
        || event_type.starts_with("member.")
        || event_type.starts_with("organization.");
    if is_ignored_meta {
        return Ok(Json(
            json!({ "ok": true, "ignored": true, "event": event_type }),
        ));
    }

    let is_past_due = event_type.contains("past_due");
    let is_paused = event_type.contains("paused");
    let is_uncanceled = event_type.contains("uncanceled") || event_type.contains("resumed");
    let is_revoke = !is_uncanceled
        && (event_type.contains("cancel")
            || event_type.contains("refund")
            || event_type.contains("dispute")
            || event_type.contains("revoked")
            || event_type.contains("expired"));

    let (target_tier, status) = if is_revoke {
        ("free", "canceled")
    } else {
        let raw_tier = payload
            .pointer("/data/metadata/planTier")
            .or_else(|| payload.pointer("/metadata/planTier"))
            .or_else(|| payload.get("planTier"))
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .or(ext_plan_tier)
            .unwrap_or_else(|| "indie_pro".to_string())
            .trim()
            .to_ascii_lowercase();
        let tier = match raw_tier.as_str() {
            "starter" => "starter",
            "indie_pro" | "pro" | "indie" => "indie_pro",
            "scale" => "scale",
            "enterprise" => "enterprise",
            "free" => "free",
            other => {
                return Err(AppError::BadRequest(format!(
                    "unsupported planTier: {other}"
                )));
            }
        };
        let next_status = if is_past_due {
            "past_due"
        } else if is_paused {
            "paused"
        } else {
            "active"
        };
        (tier, next_status)
    };

    sqlx::query(
        r#"
        INSERT INTO vendor_subscriptions (user_id, plan_tier, status, billing_provider, external_subscription_id, updated_at)
        VALUES ($1, $2, $3, $4, $5, NOW())
        ON CONFLICT (user_id) DO UPDATE
        SET plan_tier = EXCLUDED.plan_tier,
            status = EXCLUDED.status,
            billing_provider = EXCLUDED.billing_provider,
            external_subscription_id = COALESCE(EXCLUDED.external_subscription_id, vendor_subscriptions.external_subscription_id),
            updated_at = NOW()
        "#,
    )
    .bind(&resolved_user_id)
    .bind(target_tier)
    .bind(status)
    .bind(provider.as_str())
    .bind(ext_sub_id.as_deref())
    .execute(&state.db)
    .await?;

    let _ = record_audit_log(
        &state.db,
        "platform_billing",
        provider.as_str(),
        None,
        "subscription.updated",
        "vendor_subscription",
        &resolved_user_id,
        json!({ "planTier": target_tier, "status": status, "event": event_type }),
    )
    .await;

    Ok(Json(json!({
        "ok": true,
        "userId": resolved_user_id,
        "planTier": target_tier,
        "status": status,
    })))
}
