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
        return Err(AppError::BadRequest(if quote.use_managed_payment {
            "Checkout Managed Payment LIVE belum tersedia. Gunakan mode TEST.".into()
        } else {
            "Produk ini belum terhubung ke Managed Payment. Aktifkan di Pengaturan Produk.".into()
        }));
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
