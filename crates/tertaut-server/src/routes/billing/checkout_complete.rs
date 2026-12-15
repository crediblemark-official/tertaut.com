use axum::{
    Json,
    extract::{FromRequestParts, State},
    http::request::Parts,
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use super::checkout_quote::resolve_checkout_quote;
use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::ownership::{assert_product_owner, resolve_builder_id},
    services::{
        billing_connectors::{
            BillingProvider, ProviderWebhookInput, constant_time_eq, process_provider_webhook,
        },
        checkout_sessions::verify_ticket,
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
    transaction_id: Option<String>,
    ticket: Option<String>,
}

async fn authorize_test_mode(
    state: &AppState,
    parts: &mut Parts,
    app_id: &str,
    transaction_id: Option<&str>,
    ticket: Option<&str>,
) -> Result<(), AppError> {
    if let Some(provided_key) = parts
        .headers
        .get("x-tertaut-api-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let expected_test_key: Option<String> =
            sqlx::query_scalar("SELECT test_api_key FROM projects WHERE id = $1 LIMIT 1")
                .bind(app_id)
                .fetch_optional(&state.db)
                .await?;
        return match expected_test_key {
            Some(expected)
                if !expected.is_empty()
                    && constant_time_eq(expected.as_bytes(), provided_key.as_bytes()) =>
            {
                Ok(())
            }
            _ => Err(AppError::Forbidden(
                "test_api_key tidak valid untuk proyek ini".into(),
            )),
        };
    }

    if let (Some(tx_id), Some(tkt)) = (
        transaction_id.map(str::trim).filter(|s| !s.is_empty()),
        ticket.map(str::trim).filter(|s| !s.is_empty()),
    ) {
        let now = chrono::Utc::now().timestamp();
        if !verify_ticket(&state.config.better_auth_secret, tx_id, tkt, now) {
            return Err(AppError::Forbidden(
                "ticket sesi checkout test tidak valid atau kedaluwarsa".into(),
            ));
        }
        let valid_session: Option<String> = sqlx::query_scalar(
            "SELECT id FROM checkout_sessions WHERE id = $1 AND app_id = $2 AND mode = 'sandbox' AND status = 'PENDING' LIMIT 1",
        )
        .bind(tx_id)
        .bind(app_id)
        .fetch_optional(&state.db)
        .await?;
        if valid_session.is_some() {
            return Ok(());
        }
        return Err(AppError::Forbidden(
            "sesi checkout test tidak ditemukan atau sudah selesai".into(),
        ));
    }

    if let Ok(session) = CurrentSession::<AppAuthSchema>::from_request_parts(parts, state).await
        && let Ok(builder_id) = resolve_builder_id(&state.db, &session).await
        && assert_product_owner(&state.db, builder_id, app_id)
            .await
            .is_ok()
    {
        return Ok(());
    }

    Err(AppError::Forbidden(
        "x-tertaut-api-key (test_api_key), sesi pemilik proyek, atau ticket sesi checkout test wajib disertakan".into(),
    ))
}

pub async fn handle_hosted_checkout_complete(
    State(state): State<AppState>,
    mut parts: Parts,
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
        authorize_test_mode(
            &state,
            &mut parts,
            app_id,
            req.transaction_id.as_deref(),
            req.ticket.as_deref(),
        )
        .await?;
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
        ProviderWebhookInput {
            provider,
            app_id,
            external_event_id: &event_id,
            mode: "test",
            event_type: "payment.succeeded",
            customer_email: Some(&email),
            payload: json!({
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
                    "customer": { "email": email },
                    "metadata": { "transaction_id": req.transaction_id }
                }
            }),
        },
    )
    .await?;

    if let Some(key) = outcome.license_key.as_deref() {
        let proj_mp = sqlx::query(
            "SELECT builder_id, use_managed_payment, name FROM projects WHERE id = $1 LIMIT 1",
        )
        .bind(app_id)
        .fetch_optional(&state.db)
        .await?;
        if let Some(pm) = proj_mp
            && sqlx::Row::get::<bool, _>(&pm, "use_managed_payment")
        {
            let builder_id: Uuid = sqlx::Row::get(&pm, "builder_id");
            let proj_name: String = sqlx::Row::get(&pm, "name");
            if super::payments::ensure_managed_account(&state.db, builder_id)
                .await
                .is_ok()
            {
                let fee_cents = crate::services::billing_connectors::compute_mor_fee_cents(
                    quote.final_amount,
                    &quote.currency,
                );
                let net_cents = (quote.final_amount - fee_cents).max(0);
                let mpay_id = format!("mpay_{}", Uuid::now_v7());
                let pay_url = format!(
                    "{}/pay-link/?id={mpay_id}",
                    state.config.better_auth_url.trim_end_matches('/')
                );
                let _ = sqlx::query(
                    r#"
                    INSERT INTO managed_payments
                        (id, builder_id, order_id, description, customer_email, amount_cents, fee_cents,
                         net_amount_cents, currency, provider, mode, status, payment_link_url,
                         source_app_id, source_price_id, source_license_key, expires_at, paid_at)
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'sandbox', 'PAID', $11, $12, $13, $14, NOW(), NOW())
                    "#,
                )
                .bind(&mpay_id)
                .bind(builder_id)
                .bind(req.transaction_id.as_deref())
                .bind(format!("Lisensi: {proj_name}"))
                .bind(&email)
                .bind(quote.final_amount)
                .bind(fee_cents)
                .bind(net_cents)
                .bind(&quote.currency)
                .bind(&method)
                .bind(&pay_url)
                .bind(app_id)
                .bind(quote.price_id.as_deref())
                .bind(key)
                .execute(&state.db)
                .await;
            }
        }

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

        if let Err(err) = crate::routes::entitlements::sync_entitlements_from_webhook(
            &state.db,
            app_id,
            &email,
            Some(key),
            quote.price_id.as_deref(),
            &event_id,
            &outcome.action,
        )
        .await
        {
            tracing::warn!(app_id, error = %err, "failed to sync entitlements after checkout complete");
        }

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

        if let Some(tx_id) = req
            .transaction_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let _ = sqlx::query(
                "UPDATE checkout_sessions SET status = 'PAID', license_key = $2, paid_at = NOW() WHERE id = $1 AND app_id = $3 AND status = 'PENDING'",
            )
            .bind(tx_id)
            .bind(key)
            .bind(app_id)
            .execute(&state.db)
            .await;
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
                ("checkout_complete", &email),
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

pub async fn settle_live_checkout_session(
    state: &AppState,
    transaction_id: &str,
    provider_name: &str,
    external_ref: Option<&str>,
) -> Result<Value, AppError> {
    let row = sqlx::query(
        r#"
        SELECT app_id, customer_email, price_id, amount_cents, currency, status, license_key
        FROM checkout_sessions WHERE id = $1 LIMIT 1
        "#,
    )
    .bind(transaction_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("checkout session tidak ditemukan".into()))?;

    let status: String = sqlx::Row::get(&row, "status");
    if status == "PAID" {
        let existing_key: Option<String> = sqlx::Row::get(&row, "license_key");
        return Ok(json!({
            "ok": true,
            "alreadyPaid": true,
            "transactionId": transaction_id,
            "licenseKey": existing_key,
        }));
    }
    if status != "PENDING" {
        return Ok(json!({
            "ok": true,
            "ignored": true,
            "transactionId": transaction_id,
            "status": status,
        }));
    }

    let app_id: String = sqlx::Row::get(&row, "app_id");
    let email: String = sqlx::Row::get(&row, "customer_email");
    let price_id: Option<String> = sqlx::Row::get(&row, "price_id");
    let amount_cents: i64 = sqlx::Row::get(&row, "amount_cents");
    let currency: String = sqlx::Row::get(&row, "currency");

    let quote = resolve_checkout_quote(
        &state.db,
        &app_id,
        price_id.as_deref(),
        Some(&currency),
        Some(1),
        Some(amount_cents),
        None,
    )
    .await?;

    let billing_provider = if provider_name.eq_ignore_ascii_case("polar") {
        BillingProvider::Polar
    } else {
        BillingProvider::Xendit
    };
    let event_id = format!("live_chk_{transaction_id}");
    let outcome = process_provider_webhook(
        &state.db,
        ProviderWebhookInput {
            provider: billing_provider,
            app_id: &app_id,
            external_event_id: &event_id,
            mode: "live",
            event_type: "payment.succeeded",
            customer_email: Some(&email),
            payload: json!({
                "amount": amount_cents,
                "currency": currency,
                "priceId": quote.price_id,
                "customer": { "email": email },
                "metadata": { "transaction_id": transaction_id, "external_ref": external_ref }
            }),
        },
    )
    .await?;

    if let Some(key) = outcome.license_key.as_deref() {
        let updated = sqlx::query(
            "UPDATE checkout_sessions SET status = 'PAID', license_key = $2, paid_at = NOW() WHERE id = $1 AND status = 'PENDING'",
        )
        .bind(transaction_id)
        .bind(key)
        .execute(&state.db)
        .await?;
        if updated.rows_affected() == 0 {
            return Ok(json!({ "ok": true, "alreadyPaid": true, "transactionId": transaction_id }));
        }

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
            SET license_type = $2, max_seats = $3, maintenance_expires_at = $4, expires_at = $5, features = $6
            WHERE license_key = $1
            "#,
        )
        .bind(key)
        .bind(&quote.license_type)
        .bind(quote.max_seats.max(1))
        .bind(maint_exp)
        .bind(sub_exp)
        .bind(&quote.features)
        .execute(&state.db)
        .await;

        let _ = crate::routes::entitlements::sync_entitlements_from_webhook(
            &state.db,
            &app_id,
            &email,
            Some(key),
            quote.price_id.as_deref(),
            &event_id,
            &outcome.action,
        )
        .await;

        let proj_mp = sqlx::query(
            "SELECT builder_id, use_managed_payment, name FROM projects WHERE id = $1 LIMIT 1",
        )
        .bind(&app_id)
        .fetch_optional(&state.db)
        .await?;
        if let Some(pm) = proj_mp
            && sqlx::Row::get::<bool, _>(&pm, "use_managed_payment")
        {
            let builder_id: Uuid = sqlx::Row::get(&pm, "builder_id");
            let proj_name: String = sqlx::Row::get(&pm, "name");
            if super::payments::ensure_managed_account(&state.db, builder_id)
                .await
                .is_ok()
            {
                let fee_cents = crate::services::billing_connectors::compute_mor_fee_cents(
                    amount_cents,
                    &currency,
                );
                let net_cents = (amount_cents - fee_cents).max(0);
                let mpay_id = format!("mpay_{}", Uuid::now_v7());
                let pay_url = format!(
                    "{}/pay-link/?id={mpay_id}",
                    state.config.better_auth_url.trim_end_matches('/')
                );
                let _ = sqlx::query(
                    r#"
                    INSERT INTO managed_payments
                        (id, builder_id, order_id, description, customer_email, amount_cents, fee_cents,
                         net_amount_cents, currency, provider, mode, status, payment_link_url,
                         source_app_id, source_price_id, source_license_key, expires_at, paid_at)
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'live', 'PAID', $11, $12, $13, $14, NOW(), NOW())
                    "#,
                )
                .bind(&mpay_id)
                .bind(builder_id)
                .bind(transaction_id)
                .bind(format!("Lisensi: {proj_name}"))
                .bind(&email)
                .bind(amount_cents)
                .bind(fee_cents)
                .bind(net_cents)
                .bind(&currency)
                .bind(provider_name)
                .bind(&pay_url)
                .bind(&app_id)
                .bind(quote.price_id.as_deref())
                .bind(key)
                .execute(&state.db)
                .await;
            }
        }

        let _ = send_license_delivery_email(&state.http, &state.config, &email, &app_id, key).await;
        dispatch_outbound_event(
            state.db.clone(),
            state.http.clone(),
            app_id,
            "payment.succeeded".into(),
            json!({ "email": email, "licenseKey": key, "provider": provider_name, "priceId": quote.price_id, "testMode": false }),
        );
    }

    Ok(json!({
        "ok": true,
        "transactionId": transaction_id,
        "provider": provider_name,
        "licenseKey": outcome.license_key,
    }))
}
