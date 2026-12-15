use axum::{Json, extract::State, http::HeaderMap};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::resolve_builder_id,
    services::billing_connectors::{create_polar_checkout, ensure_polar_product},
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountPlanCheckoutReq {
    plan_tier: String,
    payment_method: Option<String>,
    bank_code: Option<String>,
    channel_code: Option<String>,
    phone_number: Option<String>,
}

pub async fn handle_create_account_plan_checkout(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<AccountPlanCheckoutReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let user_id = builder_id.to_string();
    let (normalized, amount_idr, label) = match req.plan_tier.trim().to_ascii_lowercase().as_str() {
        "starter" => ("starter", 149_000_i64, "Tertaut Starter ($9/bln)"),
        "indie_pro" | "pro" | "indie" => {
            ("indie_pro", 479_000_i64, "Tertaut Indie / Pro ($29/bln)")
        }
        "scale" => ("scale", 1_599_000_i64, "Tertaut Scale ($99/bln)"),
        "enterprise" => ("enterprise", 6_399_000_i64, "Tertaut Enterprise ($399/bln)"),
        other => {
            return Err(AppError::BadRequest(format!(
                "unsupported paid plan tier: {other}"
            )));
        }
    };

    let method = req
        .payment_method
        .as_deref()
        .unwrap_or("qris")
        .trim()
        .to_ascii_lowercase();

    if method == "polar" {
        let Some(polar_token) = state.config.polar_access_token.as_deref() else {
            return Err(AppError::Forbidden(
                "POLAR_ACCESS_TOKEN belum dikonfigurasi untuk checkout internasional Polar.sh"
                    .into(),
            ));
        };
        let payer_email: String = sqlx::query_scalar("SELECT email FROM builders WHERE id = $1")
            .bind(builder_id)
            .fetch_optional(&state.db)
            .await?
            .unwrap_or_else(|| "vendor@tertaut.com".to_string());
        let (product_id, amount_usd_cents, polar_label) = ensure_polar_product(
            &state.http,
            &state.config.polar_api_base,
            polar_token,
            normalized,
        )
        .await?;
        let base_url = state.config.better_auth_url.trim_end_matches('/');
        let req_origin = headers
            .get("origin")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.trim().trim_end_matches('/'))
            .filter(|s| s.starts_with("https://"))
            .unwrap_or(base_url);
        let success_url = format!(
            "{req_origin}/dashboard/billing?plan_upgraded={normalized}&checkout_id={{CHECKOUT_ID}}"
        );
        let polar = crate::services::billing_connectors::PolarClient {
            http: &state.http,
            api_base: &state.config.polar_api_base,
            token: polar_token,
        };
        let (checkout_id, checkout_url) = create_polar_checkout(
            &polar,
            &product_id,
            &user_id,
            &payer_email,
            normalized,
            &success_url,
            Some(req_origin),
        )
        .await?;

        return Ok(Json(json!({
            "ok": true,
            "provider": "polar",
            "mode": "polar",
            "sandboxMode": state.config.sandbox_mode,
            "planTier": normalized,
            "label": polar_label,
            "amountIdr": amount_idr,
            "amountUsdCents": amount_usd_cents,
            "referenceId": checkout_id,
            "checkoutUrl": checkout_url,
        })));
    }

    let Some(xendit_key) = state.config.platform_xendit_secret_key.as_deref() else {
        if state.config.sandbox_mode {
            sqlx::query(
                r#"
                INSERT INTO vendor_subscriptions (user_id, plan_tier, status, billing_provider, updated_at)
                VALUES ($1, $2, 'active', 'xendit_sandbox', NOW())
                ON CONFLICT (user_id) DO UPDATE
                SET plan_tier = EXCLUDED.plan_tier,
                    status = 'active',
                    billing_provider = 'xendit_sandbox',
                    updated_at = NOW()
                "#,
            )
            .bind(&user_id)
            .bind(normalized)
            .execute(&state.db)
            .await?;
            return Ok(Json(json!({
                "ok": true,
                "sandbox": true,
                "mode": "sandbox_instant",
                "planTier": normalized,
                "amountIdr": amount_idr,
                "label": label,
            })));
        }
        return Err(AppError::Forbidden(
            "PLATFORM_XENDIT_SECRET_KEY belum dikonfigurasi untuk checkout langganan Xendit".into(),
        ));
    };

    let external_id = format!("sub:{user_id}:{normalized}:{}", Uuid::now_v7());

    if method == "qris" {
        let resp = state
            .http
            .post("https://api.xendit.co/qr_codes")
            .header("api-version", "2022-07-31")
            .basic_auth(xendit_key, Some(""))
            .json(&json!({
                "reference_id": external_id,
                "type": "DYNAMIC",
                "currency": "IDR",
                "amount": amount_idr,
            }))
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Xendit QRIS request failed: {e}")))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "Xendit QRIS error {status}: {text}"
            )));
        }
        let body: Value = resp
            .json()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Xendit QRIS JSON: {e}")))?;

        return Ok(Json(json!({
            "ok": true,
            "provider": "xendit",
            "mode": "qris",
            "sandboxMode": state.config.sandbox_mode,
            "planTier": normalized,
            "label": label,
            "amountIdr": amount_idr,
            "referenceId": external_id,
            "qrId": body.get("id"),
            "qrString": body.get("qr_string"),
            "expiresAt": body.get("expires_at"),
        })));
    }

    if method == "va" {
        let bank_code = req
            .bank_code
            .as_deref()
            .unwrap_or("BNI")
            .trim()
            .to_ascii_uppercase();
        let resp = state
            .http
            .post("https://api.xendit.co/callback_virtual_accounts")
            .basic_auth(xendit_key, Some(""))
            .json(&json!({
                "external_id": external_id,
                "bank_code": bank_code,
                "name": "TERTAUT",
                "expected_amount": amount_idr,
                "is_closed": true,
                "is_single_use": true,
            }))
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Xendit VA request failed: {e}")))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "Xendit VA error {status}: {text}"
            )));
        }
        let body: Value = resp
            .json()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Xendit VA JSON: {e}")))?;

        return Ok(Json(json!({
            "ok": true,
            "provider": "xendit",
            "mode": "va",
            "sandboxMode": state.config.sandbox_mode,
            "planTier": normalized,
            "label": label,
            "amountIdr": amount_idr,
            "referenceId": external_id,
            "vaId": body.get("id"),
            "bankCode": body.get("bank_code"),
            "accountNumber": body.get("account_number"),
            "expiresAt": body.get("expiration_date"),
        })));
    }

    if method == "ewallet" {
        let raw_ch = req
            .channel_code
            .as_deref()
            .unwrap_or("OVO")
            .trim()
            .to_ascii_uppercase();
        let xendit_channel = match raw_ch.as_str() {
            "SHOPEEPAY" | "ID_SHOPEEPAY" => "ID_SHOPEEPAY",
            "ASTRAPAY" | "ID_ASTRAPAY" => "ID_ASTRAPAY",
            _ => "ID_OVO",
        };
        let base_url = state.config.better_auth_url.trim_end_matches('/');
        let mut channel_props = json!({
            "success_redirect_url": format!("{base_url}/dashboard?plan_upgraded={normalized}"),
            "failure_redirect_url": format!("{base_url}/dashboard?plan_failed=1"),
        });
        if xendit_channel == "ID_OVO" {
            let mut phone = req
                .phone_number
                .as_deref()
                .unwrap_or("+6281234567890")
                .trim()
                .to_string();
            if phone.starts_with('0') {
                phone = format!("+62{}", &phone[1..]);
            }
            channel_props["mobile_number"] = json!(phone);
        }

        let webhook_cb_url = if base_url.starts_with("https://") {
            format!("{base_url}/v1/webhooks/platform/xendit")
        } else {
            "https://tertaut.com/v1/webhooks/platform/xendit".to_string()
        };

        let resp = state
            .http
            .post("https://api.xendit.co/ewallets/charges")
            .header("callback-url", &webhook_cb_url)
            .header("x-callback-url", &webhook_cb_url)
            .basic_auth(xendit_key, Some(""))
            .json(&json!({
                "reference_id": external_id,
                "currency": "IDR",
                "amount": amount_idr,
                "checkout_method": "ONE_TIME_PAYMENT",
                "channel_code": xendit_channel,
                "channel_properties": channel_props,
            }))
            .send()
            .await
            .map_err(|e| {
                AppError::Internal(anyhow::anyhow!("Xendit ewallet request failed: {e}"))
            })?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "Xendit ewallet error {status}: {text}"
            )));
        }
        let body: Value = resp
            .json()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Xendit ewallet JSON: {e}")))?;
        let action_url = body
            .pointer("/actions/desktop_web_checkout_url")
            .or_else(|| body.pointer("/actions/mobile_web_checkout_url"))
            .or_else(|| body.pointer("/actions/mobile_deeplink_checkout_url"))
            .or_else(|| body.pointer("/actions/qr_checkout_string"))
            .and_then(|v| v.as_str())
            .map(str::to_string);

        return Ok(Json(json!({
            "ok": true,
            "provider": "xendit",
            "mode": "ewallet",
            "sandboxMode": state.config.sandbox_mode,
            "planTier": normalized,
            "label": label,
            "amountIdr": amount_idr,
            "referenceId": external_id,
            "ewalletId": body.get("id"),
            "channelCode": raw_ch,
            "actionUrl": action_url,
        })));
    }

    if method == "otc" {
        let outlet = req
            .channel_code
            .as_deref()
            .unwrap_or("ALFAMART")
            .trim()
            .to_ascii_uppercase();
        let retail_name = if outlet == "INDOMARET" {
            "INDOMARET"
        } else {
            "ALFAMART"
        };
        let resp = state
            .http
            .post("https://api.xendit.co/fixed_payment_code")
            .basic_auth(xendit_key, Some(""))
            .json(&json!({
                "external_id": external_id,
                "retail_outlet_name": retail_name,
                "name": "TERTAUT",
                "expected_amount": amount_idr,
                "is_single_use": true,
            }))
            .send()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("Xendit OTC request failed: {e}")))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "Xendit OTC error {status}: {text}"
            )));
        }
        let body: Value = resp
            .json()
            .await
            .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Xendit OTC JSON: {e}")))?;

        return Ok(Json(json!({
            "ok": true,
            "provider": "xendit",
            "mode": "otc",
            "sandboxMode": state.config.sandbox_mode,
            "planTier": normalized,
            "label": label,
            "amountIdr": amount_idr,
            "referenceId": external_id,
            "otcId": body.get("id"),
            "retailOutlet": retail_name,
            "paymentCode": body.get("payment_code"),
            "expiresAt": body.get("expiration_date"),
        })));
    }

    let payer_email: String = sqlx::query_scalar("SELECT email FROM builders WHERE id = $1")
        .bind(builder_id)
        .fetch_optional(&state.db)
        .await?
        .unwrap_or_else(|| "vendor@tertaut.com".to_string());

    let base_url = state.config.better_auth_url.trim_end_matches('/');
    let mut invoice_payload = json!({
        "external_id": external_id,
        "amount": amount_idr,
        "currency": "IDR",
        "payer_email": payer_email,
        "description": label,
        "success_redirect_url": format!("{base_url}/dashboard?plan_upgraded={normalized}"),
        "failure_redirect_url": format!("{base_url}/dashboard?plan_failed=1"),
    });
    if method == "card" {
        invoice_payload["payment_methods"] = json!(["CREDIT_CARD"]);
    } else if method == "paylater" {
        invoice_payload["payment_methods"] = json!(["AKULAKU"]);
    }

    let resp = state
        .http
        .post("https://api.xendit.co/v2/invoices")
        .basic_auth(xendit_key, Some(""))
        .json(&invoice_payload)
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Xendit invoice request failed: {e}")))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(AppError::BadRequest(format!(
            "Xendit invoice error {status}: {text}"
        )));
    }

    let body: Value = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Xendit invoice JSON: {e}")))?;

    Ok(Json(json!({
        "ok": true,
        "provider": "xendit",
        "mode": "invoice",
        "planTier": normalized,
        "label": label,
        "amountIdr": amount_idr,
        "referenceId": external_id,
        "invoiceId": body.get("id"),
        "checkoutUrl": body.get("invoice_url"),
    })))
}
