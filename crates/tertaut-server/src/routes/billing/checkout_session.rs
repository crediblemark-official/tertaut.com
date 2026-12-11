use axum::{Json, extract::State, http::HeaderMap};
use better_auth::integrations::axum::OptionalSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::checkout_quote::resolve_checkout_quote;
use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::is_session_product_member,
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

struct LiveCheckoutMeta<'a> {
    transaction_id: Option<String>,
    app_id: &'a str,
    email: &'a str,
    price_id: Option<&'a str>,
    amount_to_charge: i64,
    currency: &'a str,
    provider: &'a str,
    checkout_url: &'a str,
}

async fn persist_live_checkout(
    state: &AppState,
    secret: &str,
    meta: LiveCheckoutMeta<'_>,
) -> Result<Json<Value>, AppError> {
    let (transaction_id, ticket) = create_checkout_session(
        &state.db,
        secret,
        NewCheckoutSession {
            transaction_id: meta.transaction_id,
            app_id: meta.app_id,
            customer_email: meta.email,
            price_id: meta.price_id,
            amount_cents: meta.amount_to_charge,
            currency: meta.currency,
            provider: Some(meta.provider),
            checkout_url: Some(meta.checkout_url),
            mode: "live",
        },
    )
    .await?;
    Ok(Json(json!({
        "mode": "live",
        "provider": meta.provider,
        "transactionId": transaction_id,
        "ticket": ticket,
        "checkoutUrl": meta.checkout_url,
        "amountCents": meta.amount_to_charge,
        "currency": meta.currency,
    })))
}

struct LiveGatewayRequest<'a> {
    provider: &'a str,
    api_key: &'a str,
    app_id: &'a str,
    email: &'a str,
    description: &'a str,
    amount_to_charge: i64,
    currency: &'a str,
    price_id: Option<&'a str>,
    external_price_id: Option<&'a str>,
    success_redirect: &'a str,
    cancel_redirect: &'a str,
}

async fn dispatch_live_gateway(
    state: &AppState,
    req: LiveGatewayRequest<'_>,
) -> Result<(Option<String>, String), AppError> {
    let LiveGatewayRequest {
        provider,
        api_key,
        app_id,
        email,
        description,
        amount_to_charge,
        currency,
        price_id,
        external_price_id,
        success_redirect,
        cancel_redirect,
    } = req;
    match provider {
        "xendit" => {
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
                    "currency": currency,
                    "success_redirect_url": success_redirect,
                }))
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Xendit checkout gagal: {e}")))?;
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or_default();
            if status.is_success()
                && let Some(url) = body.get("invoice_url").and_then(|v| v.as_str())
            {
                return Ok((Some(ext_id), url.to_string()));
            }
            Err(AppError::BadRequest(format!(
                "Xendit checkout ditolak ({status}): {}",
                body.get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("periksa API key Xendit")
            )))
        }
        "mayar" => {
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
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or_default();
            if status.is_success()
                && let Some(url) = body.pointer("/data/link").and_then(|v| v.as_str())
            {
                return Ok((None, url.to_string()));
            }
            Err(AppError::BadRequest(format!(
                "Mayar checkout ditolak ({status}): {}",
                body.get("messages")
                    .and_then(|v| v.as_str())
                    .unwrap_or("periksa API key Mayar")
            )))
        }
        "midtrans" => {
            let ext_id = format!("trt_{}", Uuid::now_v7());
            let endpoint = if api_key.starts_with("SB-Mid-server-") {
                "https://app.sandbox.midtrans.com/snap/v1/transactions"
            } else {
                "https://app.midtrans.com/snap/v1/transactions"
            };
            let item_name: String = description.chars().take(50).collect();
            let resp = state
                .http
                .post(endpoint)
                .basic_auth(api_key, Some(""))
                .json(&json!({
                    "transaction_details": {
                        "order_id": ext_id,
                        "gross_amount": amount_to_charge,
                    },
                    "customer_details": { "email": email },
                    "item_details": [{
                        "id": price_id.unwrap_or(app_id),
                        "price": amount_to_charge,
                        "quantity": 1,
                        "name": item_name,
                    }],
                    "callbacks": { "finish": success_redirect },
                    "custom_field1": app_id,
                    "custom_field2": email,
                    "custom_field3": price_id.unwrap_or(""),
                }))
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Midtrans Snap gagal: {e}")))?;
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or_default();
            if status.is_success()
                && let Some(url) = body.get("redirect_url").and_then(|v| v.as_str())
            {
                return Ok((Some(ext_id), url.to_string()));
            }
            Err(AppError::BadRequest(format!(
                "Midtrans Snap ditolak ({status}): {}",
                body.pointer("/error_messages/0")
                    .and_then(|v| v.as_str())
                    .unwrap_or("periksa Server Key Midtrans")
            )))
        }
        "stripe" => {
            let unit_amount = amount_to_charge.to_string();
            let cur_lower = currency.to_ascii_lowercase();
            let mut form = vec![
                ("mode", "payment".to_string()),
                ("customer_email", email.to_string()),
                ("line_items[0][price_data][currency]", cur_lower),
                (
                    "line_items[0][price_data][product_data][name]",
                    description.to_string(),
                ),
                ("line_items[0][price_data][unit_amount]", unit_amount),
                ("line_items[0][quantity]", "1".to_string()),
                ("metadata[app_id]", app_id.to_string()),
                ("metadata[customer_email]", email.to_string()),
                ("success_url", success_redirect.to_string()),
                ("cancel_url", cancel_redirect.to_string()),
            ];
            if let Some(pid) = price_id {
                form.push(("metadata[price_id]", pid.to_string()));
            }
            let resp = state
                .http
                .post("https://api.stripe.com/v1/checkout/sessions")
                .bearer_auth(api_key)
                .form(&form)
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Stripe checkout gagal: {e}")))?;
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or_default();
            if status.is_success()
                && let Some(url) = body.get("url").and_then(|v| v.as_str())
            {
                return Ok((None, url.to_string()));
            }
            Err(AppError::BadRequest(format!(
                "Stripe checkout ditolak ({status}): {}",
                body.pointer("/error/message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("periksa Secret Key Stripe")
            )))
        }
        "paddle" => {
            let endpoint = if api_key.starts_with("pdl_sdbx_") {
                "https://sandbox-api.paddle.com/transactions"
            } else {
                "https://api.paddle.com/transactions"
            };
            let item = if let Some(ext_pid) = external_price_id {
                json!({ "price_id": ext_pid, "quantity": 1 })
            } else {
                json!({
                    "price": {
                        "description": description,
                        "name": description,
                        "unit_price": {
                            "amount": amount_to_charge.to_string(),
                            "currency_code": currency,
                        },
                        "product": {
                            "name": description,
                            "tax_category": "standard",
                        },
                    },
                    "quantity": 1,
                })
            };
            let resp = state
                .http
                .post(endpoint)
                .bearer_auth(api_key)
                .json(&json!({
                    "items": [item],
                    "customer_email": email,
                    "custom_data": {
                        "app_id": app_id,
                        "price_id": price_id,
                        "customer_email": email,
                    },
                    "checkout": { "url": success_redirect },
                }))
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Paddle checkout gagal: {e}")))?;
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or_default();
            if status.is_success()
                && let Some(url) = body.pointer("/data/checkout/url").and_then(|v| v.as_str())
            {
                let tx_id = body
                    .pointer("/data/id")
                    .and_then(|v| v.as_str())
                    .map(ToString::to_string);
                return Ok((tx_id, url.to_string()));
            }
            Err(AppError::BadRequest(format!(
                "Paddle checkout ditolak ({status}): {}",
                body.pointer("/error/detail")
                    .and_then(|v| v.as_str())
                    .unwrap_or("periksa API key Paddle Billing")
            )))
        }
        "polar" => {
            let Some(ext_pid) = external_price_id else {
                return Err(AppError::BadRequest(
                    "Polar.sh memerlukan External Product ID (prod_...) pada paket harga di Pricing & Plans"
                        .into(),
                ));
            };
            let endpoint = if api_key.contains("sandbox") {
                "https://sandbox-api.polar.sh/v1/checkouts/"
            } else {
                "https://api.polar.sh/v1/checkouts/"
            };
            let resp = state
                .http
                .post(endpoint)
                .bearer_auth(api_key)
                .json(&json!({
                    "products": [ext_pid],
                    "customer_email": email,
                    "success_url": success_redirect,
                    "metadata": {
                        "app_id": app_id,
                        "price_id": price_id.unwrap_or(""),
                        "customer_email": email,
                    },
                }))
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Polar checkout gagal: {e}")))?;
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or_default();
            if status.is_success()
                && let Some(url) = body.get("url").and_then(|v| v.as_str())
            {
                return Ok((None, url.to_string()));
            }
            Err(AppError::BadRequest(format!(
                "Polar checkout ditolak ({status}): {}",
                body.get("detail")
                    .and_then(|v| v.as_str())
                    .unwrap_or("periksa Access Token & Product ID Polar")
            )))
        }
        "creem" => {
            let Some(ext_pid) = external_price_id else {
                return Err(AppError::BadRequest(
                    "Creem.io memerlukan External Product ID (prod_...) pada paket harga di Pricing & Plans"
                        .into(),
                ));
            };
            let endpoint = if api_key.starts_with("creem_test_") {
                "https://test-api.creem.io/v1/checkouts"
            } else {
                "https://api.creem.io/v1/checkouts"
            };
            let resp = state
                .http
                .post(endpoint)
                .header("x-api-key", api_key)
                .json(&json!({
                    "product_id": ext_pid,
                    "customer": { "email": email },
                    "success_url": success_redirect,
                    "metadata": {
                        "app_id": app_id,
                        "price_id": price_id.unwrap_or(""),
                        "customer_email": email,
                    },
                }))
                .send()
                .await
                .map_err(|e| AppError::Internal(anyhow::anyhow!("Creem checkout gagal: {e}")))?;
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or_default();
            if status.is_success()
                && let Some(url) = body.get("checkout_url").and_then(|v| v.as_str())
            {
                return Ok((None, url.to_string()));
            }
            Err(AppError::BadRequest(format!(
                "Creem checkout ditolak ({status}): {}",
                body.get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("periksa API key & Product ID Creem")
            )))
        }
        other => Err(AppError::BadRequest(format!(
            "gateway '{other}' belum didukung untuk hosted checkout"
        ))),
    }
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

    if req.test_mode == Some(true)
        && !state.config.sandbox_mode
        && !product_is_test
        && !bearer_is_test
        && !session_is_member
    {
        return Err(AppError::Forbidden(
            "mode test pada produk live memerlukan login pemilik produk atau header x-tertaut-api-key (test_api_key)".into(),
        ));
    }

    let is_test = state.config.sandbox_mode
        || product_is_test
        || bearer_is_test
        || (req.test_mode == Some(true) && session_is_member);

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

    if is_test {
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
    let preference_group = if method == "card" || quote.currency == "USD" {
        "global"
    } else {
        "local"
    };
    let connector = sqlx::query(
        r#"
        SELECT provider, api_key FROM billing_connectors
        WHERE builder_id = $1 AND enabled = TRUE AND api_key <> ''
        ORDER BY CASE
            WHEN $2 = 'global' AND provider = 'stripe' THEN 0
            WHEN $2 = 'global' AND provider IN ('polar', 'paddle', 'creem') THEN 1
            WHEN $2 = 'local' AND provider = 'mayar' THEN 0
            WHEN $2 = 'local' AND provider IN ('xendit', 'midtrans') THEN 1
            ELSE 2
        END, updated_at DESC
        LIMIT 1
        "#,
    )
    .bind(quote.builder_id)
    .bind(preference_group)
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
        let cancel_redirect = format!("{base_url}/pay/?app={app_id}");

        let external_price_id: Option<String> = if let Some(pid) = quote.price_id.as_deref() {
            sqlx::query_scalar("SELECT external_price_id FROM product_prices WHERE id = $1 LIMIT 1")
                .bind(pid)
                .fetch_optional(&state.db)
                .await?
                .flatten()
                .map(|s: String| s.trim().to_string())
                .filter(|s| !s.is_empty())
        } else {
            None
        };

        let (ext_tx_id, url) = dispatch_live_gateway(
            &state,
            LiveGatewayRequest {
                provider: &provider,
                api_key: &api_key,
                app_id,
                email: &email,
                description: &description,
                amount_to_charge,
                currency: &quote.currency,
                price_id: quote.price_id.as_deref(),
                external_price_id: external_price_id.as_deref(),
                success_redirect: &success_redirect,
                cancel_redirect: &cancel_redirect,
            },
        )
        .await?;

        return persist_live_checkout(
            &state,
            secret,
            LiveCheckoutMeta {
                transaction_id: ext_tx_id,
                app_id,
                email: &email,
                price_id: quote.price_id.as_deref(),
                amount_to_charge,
                currency: &quote.currency,
                provider: &provider,
                checkout_url: &url,
            },
        )
        .await;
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
