use axum::{Json, extract::State, http::HeaderMap};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::checkout_quote::resolve_checkout_quote;
use crate::{
    error::AppError,
    services::{
        billing_connectors::constant_time_eq,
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
    let is_test = req.test_mode.unwrap_or(false) || bearer_is_test;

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

    let secret = state.config.better_auth_secret.as_str();

    if is_test || state.config.sandbox_mode {
        let (transaction_id, ticket) = create_checkout_session(
            &state.db,
            secret,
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
        return Ok(Json(json!({
            "mode": "sandbox",
            "testMode": is_test,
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
        })));
    }

    let method = req
        .payment_method
        .as_deref()
        .unwrap_or("qris")
        .to_ascii_lowercase();
    let preferred_provider = if method == "card" || quote.currency == "USD" {
        "stripe"
    } else {
        "mayar"
    };
    let connector = sqlx::query(
        r#"
        SELECT provider, api_key FROM billing_connectors
        WHERE builder_id = $1 AND enabled = TRUE AND api_key <> ''
        ORDER BY CASE WHEN provider = $2 THEN 0 ELSE 1 END
        LIMIT 1
        "#,
    )
    .bind(quote.builder_id)
    .bind(preferred_provider)
    .fetch_optional(&state.db)
    .await?;

    if amount_to_charge > 0
        && let Some(conn) = connector
    {
        let provider: String = conn.get("provider");
        let api_key: String = conn.get("api_key");
        let base_url = state.config.better_auth_url.trim_end_matches('/');
        let custom_success: Option<String> =
            sqlx::query_scalar("SELECT checkout_success_url FROM builders WHERE id = $1 LIMIT 1")
                .bind(quote.builder_id)
                .fetch_optional(&state.db)
                .await?
                .flatten()
                .map(|s: String| s.trim().to_string())
                .filter(|s| s.starts_with("https://") || s.starts_with("http://"));
        let success_redirect = custom_success.unwrap_or_else(|| format!("{base_url}/portal/"));

        if provider == "xendit" {
            let ext_id = format!("trt_{}", Uuid::now_v7());
            let resp = state
                .http
                .post("https://api.xendit.co/v2/invoices")
                .basic_auth(api_key, Some(""))
                .json(&json!({
                    "external_id": ext_id,
                    "amount": amount_to_charge,
                    "payer_email": email,
                    "description": format!("Lisensi {description} ({app_id})"),
                    "currency": quote.currency,
                    "success_redirect_url": success_redirect,
                }))
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Xendit checkout gagal: {e}")))?;

            if resp.status().is_success() {
                let body: Value = resp.json().await.unwrap_or_default();
                if let Some(url) = body.get("invoice_url").and_then(|v| v.as_str()) {
                    let (transaction_id, ticket) = create_checkout_session(
                        &state.db,
                        secret,
                        NewCheckoutSession {
                            transaction_id: Some(ext_id.clone()),
                            app_id,
                            customer_email: &email,
                            price_id: quote.price_id.as_deref(),
                            amount_cents: amount_to_charge,
                            currency: &quote.currency,
                            provider: Some("xendit"),
                            checkout_url: Some(url),
                            mode: "live",
                        },
                    )
                    .await?;
                    return Ok(Json(json!({
                        "mode": "live",
                        "provider": "xendit",
                        "transactionId": transaction_id,
                        "ticket": ticket,
                        "checkoutUrl": url,
                        "amountCents": amount_to_charge,
                        "currency": quote.currency,
                    })));
                }
            }
        } else if provider == "mayar" {
            let resp = state
                .http
                .post("https://api.mayar.id/hl/v1/payment/create")
                .bearer_auth(api_key)
                .json(&json!({
                    "name": email,
                    "email": email,
                    "amount": amount_to_charge,
                    "description": format!("Lisensi {description} ({app_id})"),
                    "redirectUrl": success_redirect,
                }))
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Mayar checkout gagal: {e}")))?;

            if resp.status().is_success() {
                let body: Value = resp.json().await.unwrap_or_default();
                if let Some(url) = body.pointer("/data/link").and_then(|v| v.as_str()) {
                    let (transaction_id, ticket) = create_checkout_session(
                        &state.db,
                        secret,
                        NewCheckoutSession {
                            transaction_id: None,
                            app_id,
                            customer_email: &email,
                            price_id: quote.price_id.as_deref(),
                            amount_cents: amount_to_charge,
                            currency: &quote.currency,
                            provider: Some("mayar"),
                            checkout_url: Some(url),
                            mode: "live",
                        },
                    )
                    .await?;
                    return Ok(Json(json!({
                        "mode": "live",
                        "provider": "mayar",
                        "transactionId": transaction_id,
                        "ticket": ticket,
                        "checkoutUrl": url,
                        "amountCents": amount_to_charge,
                        "currency": quote.currency,
                    })));
                }
            }
        } else if provider == "stripe" {
            let unit_amount = amount_to_charge.to_string();
            let cur_lower = quote.currency.to_ascii_lowercase();
            let form = [
                ("mode", "payment".to_string()),
                ("customer_email", email.clone()),
                ("line_items[0][price_data][currency]", cur_lower),
                (
                    "line_items[0][price_data][product_data][name]",
                    description.clone(),
                ),
                ("line_items[0][price_data][unit_amount]", unit_amount),
                ("line_items[0][quantity]", "1".to_string()),
                ("success_url", success_redirect),
                ("cancel_url", format!("{base_url}/pay/?app={app_id}")),
            ];
            let resp = state
                .http
                .post("https://api.stripe.com/v1/checkout/sessions")
                .bearer_auth(api_key)
                .form(&form)
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Stripe checkout gagal: {e}")))?;

            if resp.status().is_success() {
                let body: Value = resp.json().await.unwrap_or_default();
                if let Some(url) = body.get("url").and_then(|v| v.as_str()) {
                    let (transaction_id, ticket) = create_checkout_session(
                        &state.db,
                        secret,
                        NewCheckoutSession {
                            transaction_id: None,
                            app_id,
                            customer_email: &email,
                            price_id: quote.price_id.as_deref(),
                            amount_cents: amount_to_charge,
                            currency: &quote.currency,
                            provider: Some("stripe"),
                            checkout_url: Some(url),
                            mode: "live",
                        },
                    )
                    .await?;
                    return Ok(Json(json!({
                        "mode": "live",
                        "provider": "stripe",
                        "transactionId": transaction_id,
                        "ticket": ticket,
                        "checkoutUrl": url,
                        "amountCents": amount_to_charge,
                        "currency": quote.currency,
                    })));
                }
            }
        }
    }

    if state.config.sandbox_mode {
        return Ok(Json(json!({
            "mode": "sandbox",
            "canSimulate": true,
            "appId": app_id,
            "priceId": quote.price_id,
            "productName": description,
            "listAmount": quote.list_amount,
            "discountAmount": quote.discount_amount,
            "amountCents": amount_to_charge,
            "currency": quote.currency,
        })));
    }

    Err(AppError::BadRequest(
        "belum ada gateway pembayaran live dengan API Key aktif untuk produk ini".into(),
    ))
}
