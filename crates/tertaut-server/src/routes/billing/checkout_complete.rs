use axum::{Json, extract::State, http::HeaderMap};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::checkout_quote::resolve_checkout_quote;
use crate::{
    error::AppError,
    services::{
        billing_connectors::{BillingProvider, constant_time_eq, process_provider_webhook},
        email::send_license_delivery_email,
        outbound_webhooks::dispatch_outbound_event,
    },
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostedCheckoutCompleteReq {
    app_id: String,
    customer_email: String,
    payment_method: Option<String>,
    price_id: Option<String>,
    currency: Option<String>,
    quantity: Option<i32>,
    custom_amount: Option<i64>,
    coupon_code: Option<String>,
    test_mode: Option<bool>,
}

pub async fn handle_hosted_checkout_complete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<HostedCheckoutCompleteReq>,
) -> Result<Json<Value>, AppError> {
    let app_id = req.app_id.trim();
    let email = req.customer_email.trim().to_ascii_lowercase();
    if app_id.is_empty() || !email.contains('@') {
        return Err(AppError::BadRequest(
            "appId dan customerEmail valid wajib diisi".into(),
        ));
    }

    if !state.config.sandbox_mode {
        if req.test_mode != Some(true) {
            return Err(AppError::Forbidden(
                "sandbox instant checkout dinonaktifkan di mode live".into(),
            ));
        }
        let provided_key = headers
            .get("x-tertaut-api-key")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                AppError::Forbidden(
                    "x-tertaut-api-key (test_api_key) wajib diisi untuk testMode di mode live"
                        .into(),
                )
            })?;
        let expected_test_key: Option<String> =
            sqlx::query_scalar("SELECT test_api_key FROM projects WHERE id = $1 LIMIT 1")
                .bind(app_id)
                .fetch_optional(&state.db)
                .await?;
        match expected_test_key {
            Some(expected)
                if !expected.is_empty()
                    && constant_time_eq(expected.as_bytes(), provided_key.as_bytes()) => {}
            _ => {
                return Err(AppError::Forbidden(
                    "test_api_key tidak valid untuk proyek ini".into(),
                ));
            }
        }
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

    let method = req
        .payment_method
        .as_deref()
        .unwrap_or("qris")
        .to_ascii_lowercase();
    let provider = if method == "card" || quote.currency == "USD" {
        BillingProvider::Stripe
    } else {
        BillingProvider::Mayar
    };
    let event_id = format!("chk_sbx_{}", Uuid::now_v7());

    let outcome = process_provider_webhook(
        &state.db,
        provider,
        app_id,
        &event_id,
        "payment.succeeded",
        Some(&email),
        json!({
            "id": event_id,
            "event": "payment.succeeded",
            "sandbox": true,
            "testMode": true,
            "data": {
                "amount": quote.final_amount,
                "currency": quote.currency,
                "method": method,
                "priceId": quote.price_id,
                "couponCode": quote.coupon_code,
                "customer": { "email": email }
            }
        }),
    )
    .await?;

    if let Some(key) = outcome.license_key.as_deref() {
        let total_seats = quote.max_seats.saturating_mul(quote.quantity).max(1);
        let maint_exp = quote
            .maintenance_days
            .map(|d| chrono::Utc::now() + chrono::Duration::days(i64::from(d)));
        let sub_exp = if quote.pricing_model == "subscription" {
            let days = if quote.billing_interval.as_deref() == Some("year") {
                365
            } else {
                30
            };
            Some(chrono::Utc::now() + chrono::Duration::days(days))
        } else {
            None
        };

        let _ = sqlx::query(
            r#"
            UPDATE licenses
            SET license_type = $2,
                max_seats = $3,
                maintenance_expires_at = $4,
                expires_at = $5,
                features = $6
            WHERE license_key = $1
            "#,
        )
        .bind(key)
        .bind(&quote.license_type)
        .bind(total_seats)
        .bind(maint_exp)
        .bind(sub_exp)
        .bind(&quote.features)
        .execute(&state.db)
        .await;

        if let Some(credits) = quote.credits_grant {
            let total_credits = credits.saturating_mul(i64::from(quote.quantity));
            if total_credits > 0 {
                let _ = sqlx::query(
                    r#"
                    INSERT INTO credit_wallets (id, app_id, customer_email, balance_credits, updated_at)
                    VALUES ($1, $2, $3, $4, NOW())
                    ON CONFLICT (app_id, customer_email) DO UPDATE
                    SET balance_credits = credit_wallets.balance_credits + EXCLUDED.balance_credits,
                        updated_at = NOW()
                    "#,
                )
                .bind(Uuid::now_v7())
                .bind(app_id)
                .bind(&email)
                .bind(total_credits)
                .execute(&state.db)
                .await;
            }
        }

        if let Some(cid) = quote.coupon_id.as_deref() {
            let _ = sqlx::query(
                "UPDATE product_coupons SET redeemed_count = redeemed_count + 1 WHERE id = $1",
            )
            .bind(cid)
            .execute(&state.db)
            .await;
        }

        if let Err(err) =
            send_license_delivery_email(&state.http, &state.config, &email, app_id, key).await
        {
            tracing::error!(app_id, %email, error = %err, "failed to send license delivery email");
            let _ = crate::services::audit::record_audit_log(
                &state.db,
                "checkout_complete",
                &email,
                Some(app_id),
                "email.failed",
                "license",
                key,
                json!({ "email": email, "error": err.to_string() }),
            )
            .await;
        }
        dispatch_outbound_event(
            state.db.clone(),
            state.http.clone(),
            app_id.to_string(),
            "payment.succeeded".into(),
            json!({ "email": email, "licenseKey": key, "provider": "sandbox_checkout", "priceId": quote.price_id, "testMode": true }),
        );
    }

    Ok(Json(json!({
        "ok": true,
        "sandbox": true,
        "testMode": true,
        "appId": app_id,
        "priceId": quote.price_id,
        "amountCents": quote.final_amount,
        "currency": quote.currency,
        "licenseKey": outcome.license_key,
        "portalUrl": "/portal/"
    })))
}
