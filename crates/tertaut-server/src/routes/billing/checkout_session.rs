use axum::{Json, extract::State, http::HeaderMap};
use better_auth::integrations::axum::OptionalSession;
use serde::Deserialize;
use serde_json::{Value, json};

use super::checkout_quote::resolve_checkout_quote;
use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::is_session_product_member,
    services::{
        billing_connectors::{
            PolarClient, constant_time_eq, create_polar_managed_checkout,
            ensure_polar_managed_product,
        },
        checkout_sessions::{NewCheckoutSession, create_checkout_session},
    },
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckoutSessionReq {
    app_id: String,
    customer_email: String,
    payment_method: Option<String>,
    bank_code: Option<String>,
    price_id: Option<String>,
    currency: Option<String>,
    quantity: Option<i32>,
    custom_amount: Option<i64>,
    coupon_code: Option<String>,
    override_amount_cents: Option<i64>,
    description: Option<String>,
    test_mode: Option<bool>,
}

pub async fn handle_create_checkout_session(
    session: OptionalSession<AppAuthSchema>,
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CheckoutSessionReq>,
) -> Result<Json<Value>, AppError> {
    let app_id = req.app_id.trim();
    let email = req.customer_email.trim().to_ascii_lowercase();
    if app_id.is_empty() || !email.contains('@') {
        return Err(AppError::BadRequest(
            "appId dan customerEmail valid wajib diisi".into(),
        ));
    }

    let quote = resolve_checkout_quote(
        &state.db,
        app_id,
        req.price_id.as_deref(),
        req.currency.as_deref(),
        req.quantity,
        req.custom_amount,
        req.coupon_code.as_deref(),
    )
    .await?;

    let mut amount_to_charge = quote.final_amount;
    let mut description = quote.product_name.clone();

    let bearer = headers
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
    let bearer_is_live =
        !bearer.is_empty() && constant_time_eq(quote.project_api_key.as_bytes(), bearer.as_bytes());
    let bearer_is_test = !bearer.is_empty()
        && !quote.project_test_api_key.is_empty()
        && constant_time_eq(quote.project_test_api_key.as_bytes(), bearer.as_bytes());
    let product_is_test = quote.product_mode.eq_ignore_ascii_case("test");
    let session_is_member = is_session_product_member(&state.db, &session, app_id).await;
    let wants_test = req.test_mode == Some(true);

    if wants_test && !product_is_test && !bearer_is_test && !session_is_member {
        return Err(AppError::Forbidden(
            "mode test pada produk live memerlukan login pemilik produk atau header x-tertaut-api-key (test_api_key)".into(),
        ));
    }

    let is_test = product_is_test || bearer_is_test || (wants_test && session_is_member);

    if let Some(override_amt) = req.override_amount_cents {
        if !bearer_is_live && !bearer_is_test {
            return Err(AppError::Unauthorized(
                "overrideAmountCents memerlukan Authorization: Bearer <projectApiKey> S2S".into(),
            ));
        }
        if override_amt < 0 {
            return Err(AppError::BadRequest(
                "overrideAmountCents tidak boleh negatif".into(),
            ));
        }
        amount_to_charge = override_amt;
        if let Some(desc) = req.description.as_deref().filter(|s| !s.trim().is_empty()) {
            description = desc.trim().to_string();
        }
    }

    if !is_test {
        if !quote.use_managed_payment {
            return Err(AppError::BadRequest(
                "Produk ini belum terhubung ke Managed Payment. Aktifkan di Pengaturan Produk."
                    .into(),
            ));
        }
        return create_live_managed_checkout(
            &state,
            app_id,
            &email,
            &quote,
            amount_to_charge,
            &description,
            req.payment_method.as_deref(),
            req.bank_code.as_deref(),
        )
        .await;
    }

    let (transaction_id, ticket) = create_checkout_session(
        &state.db,
        state.config.better_auth_secret.as_str(),
        NewCheckoutSession {
            transaction_id: None,
            app_id,
            customer_email: &email,
            price_id: quote.price_id.as_deref(),
            amount_cents: amount_to_charge,
            currency: &quote.currency,
            provider: None,
            checkout_url: None,
            mode: "sandbox",
        },
    )
    .await?;

    Ok(Json(json!({
        "mode": "sandbox",
        "testMode": true,
        "transactionId": transaction_id,
        "ticket": ticket,
        "canSimulate": true,
        "appId": app_id,
        "priceId": quote.price_id,
        "productName": description,
        "listAmount": quote.list_amount,
        "discountAmount": quote.discount_amount,
        "amountCents": amount_to_charge,
        "currency": quote.currency,
    })))
}

#[allow(clippy::too_many_arguments)]
async fn create_live_managed_checkout(
    state: &AppState,
    app_id: &str,
    email: &str,
    quote: &super::checkout_quote::CheckoutQuote,
    amount_to_charge: i64,
    description: &str,
    payment_method: Option<&str>,
    bank_code: Option<&str>,
) -> Result<Json<Value>, AppError> {
    let base_url = state.config.better_auth_url.trim_end_matches('/');
    let method = payment_method
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(if quote.currency == "USD" {
            "card"
        } else {
            "qris"
        })
        .to_ascii_lowercase();

    if quote.currency == "USD" {
        let polar_token = state
            .config
            .polar_access_token
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                AppError::Forbidden(
                    "POLAR_ACCESS_TOKEN belum dikonfigurasi untuk pembayaran USD LIVE".into(),
                )
            })?;
        let (transaction_id, ticket) = create_checkout_session(
            &state.db,
            state.config.better_auth_secret.as_str(),
            NewCheckoutSession {
                transaction_id: None,
                app_id,
                customer_email: email,
                price_id: quote.price_id.as_deref(),
                amount_cents: amount_to_charge,
                currency: &quote.currency,
                provider: Some("polar"),
                checkout_url: None,
                mode: "live",
            },
        )
        .await?;
        let success_url =
            format!("{base_url}/pay/?app={app_id}&tx={transaction_id}&ticket={ticket}");
        let polar_prod =
            ensure_polar_managed_product(&state.http, &state.config.polar_api_base, polar_token)
                .await?;
        let polar = PolarClient {
            http: &state.http,
            api_base: &state.config.polar_api_base,
            token: polar_token,
        };
        let (_checkout_id, checkout_url) = create_polar_managed_checkout(
            &polar,
            &polar_prod,
            &transaction_id,
            app_id,
            email,
            amount_to_charge,
            &success_url,
        )
        .await?;
        let _ = sqlx::query("UPDATE checkout_sessions SET checkout_url = $2 WHERE id = $1")
            .bind(&transaction_id)
            .bind(&checkout_url)
            .execute(&state.db)
            .await;

        return Ok(Json(json!({
            "mode": "live",
            "provider": "polar",
            "paymentMethod": "card",
            "transactionId": transaction_id,
            "ticket": ticket,
            "checkoutUrl": checkout_url,
            "appId": app_id,
            "priceId": quote.price_id,
            "productName": description,
            "listAmount": quote.list_amount,
            "discountAmount": quote.discount_amount,
            "amountCents": amount_to_charge,
            "currency": quote.currency,
        })));
    }

    let xendit_key = state
        .config
        .platform_xendit_secret_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            AppError::Forbidden(
                "PLATFORM_XENDIT_SECRET_KEY belum dikonfigurasi untuk pembayaran IDR LIVE".into(),
            )
        })?;
    let (transaction_id, ticket) = create_checkout_session(
        &state.db,
        state.config.better_auth_secret.as_str(),
        NewCheckoutSession {
            transaction_id: None,
            app_id,
            customer_email: email,
            price_id: quote.price_id.as_deref(),
            amount_cents: amount_to_charge,
            currency: &quote.currency,
            provider: Some("xendit"),
            checkout_url: None,
            mode: "live",
        },
    )
    .await?;
    let external_id = format!("chk:{transaction_id}");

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
                "amount": amount_to_charge,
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
            "mode": "live",
            "provider": "xendit",
            "paymentMethod": "qris",
            "transactionId": transaction_id,
            "ticket": ticket,
            "qrId": body.get("id"),
            "qrString": body.get("qr_string"),
            "appId": app_id,
            "priceId": quote.price_id,
            "productName": description,
            "amountCents": amount_to_charge,
            "currency": quote.currency,
        })));
    }

    if method == "va" {
        let bank = bank_code
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("BNI")
            .to_ascii_uppercase();
        let resp = state
            .http
            .post("https://api.xendit.co/callback_virtual_accounts")
            .basic_auth(xendit_key, Some(""))
            .json(&json!({
                "external_id": external_id,
                "bank_code": bank,
                "name": description,
                "is_closed": true,
                "is_single_use": true,
                "expected_amount": amount_to_charge,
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
            "mode": "live",
            "provider": "xendit",
            "paymentMethod": "va",
            "transactionId": transaction_id,
            "ticket": ticket,
            "vaId": body.get("id"),
            "bankCode": bank,
            "accountNumber": body.get("account_number"),
            "appId": app_id,
            "priceId": quote.price_id,
            "productName": description,
            "amountCents": amount_to_charge,
            "currency": quote.currency,
        })));
    }

    let return_url = format!("{base_url}/pay/?app={app_id}&tx={transaction_id}&ticket={ticket}");
    let resp = state
        .http
        .post("https://api.xendit.co/v2/invoices")
        .basic_auth(xendit_key, Some(""))
        .json(&json!({
            "external_id": external_id,
            "amount": amount_to_charge,
            "currency": "IDR",
            "payer_email": email,
            "description": description,
            "success_redirect_url": return_url,
            "failure_redirect_url": format!("{base_url}/pay/?app={app_id}"),
        }))
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Xendit Invoice request failed: {e}")))?;
    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(AppError::BadRequest(format!(
            "Xendit Invoice error {status}: {text}"
        )));
    }
    let body: Value = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Xendit Invoice JSON: {e}")))?;
    let checkout_url = body
        .get("invoice_url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            AppError::Internal(anyhow::anyhow!("Xendit response missing invoice_url"))
        })?;
    let _ = sqlx::query("UPDATE checkout_sessions SET checkout_url = $2 WHERE id = $1")
        .bind(&transaction_id)
        .bind(checkout_url)
        .execute(&state.db)
        .await;

    Ok(Json(json!({
        "mode": "live",
        "provider": "xendit",
        "paymentMethod": method,
        "transactionId": transaction_id,
        "ticket": ticket,
        "checkoutUrl": checkout_url,
        "appId": app_id,
        "priceId": quote.price_id,
        "productName": description,
        "amountCents": amount_to_charge,
        "currency": quote.currency,
    })))
}
