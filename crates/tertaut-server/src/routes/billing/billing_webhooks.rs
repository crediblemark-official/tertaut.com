use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::HeaderMap,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;

use crate::{
    error::AppError,
    services::{
        billing_connectors::{
            BillingProvider, process_provider_webhook, verify_provider_webhook_signature,
        },
        email::{
            VendorSaleEmailParams, send_license_delivery_email, send_vendor_sale_notification_email,
        },
        outbound_webhooks::dispatch_outbound_event,
    },
    state::AppState,
};

pub async fn handle_billing_webhook(
    State(state): State<AppState>,
    Path((provider_str, app_id)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, AppError> {
    let provider = BillingProvider::parse(&provider_str)?;
    let payload: Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("invalid webhook JSON: {e}")))?;

    let secret_opt = sqlx::query_scalar::<_, String>(
        r#"
        SELECT bc.webhook_secret
        FROM billing_connectors bc
        JOIN projects p ON p.builder_id = bc.builder_id
        WHERE p.id = $1 AND bc.provider = $2 AND bc.enabled = TRUE
        LIMIT 1
        "#,
    )
    .bind(&app_id)
    .bind(provider.as_str())
    .fetch_optional(&state.db)
    .await?;

    let Some(secret) = secret_opt.filter(|s| !s.trim().is_empty()) else {
        return Err(AppError::Unauthorized(
            "konektor billing tidak aktif atau webhook secret belum dikonfigurasi".into(),
        ));
    };

    if !verify_provider_webhook_signature(provider, &secret, &headers, &body, &payload) {
        return Err(AppError::Unauthorized(
            "invalid or missing webhook signature".into(),
        ));
    }

    let event_id = payload
        .get("id")
        .or_else(|| payload.get("event_id"))
        .or_else(|| payload.get("order_id"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("hash_{}", hex::encode(Sha256::digest(&body))));

    let raw_event_type = payload
        .get("type")
        .or_else(|| payload.get("event"))
        .or_else(|| payload.get("eventType"))
        .or_else(|| payload.get("event_type"))
        .or_else(|| payload.get("transaction_status"))
        .and_then(|v| v.as_str())
        .unwrap_or("payment.completed");
    let event_type = match raw_event_type.to_ascii_lowercase().as_str() {
        "settlement" | "capture" | "transaction.completed" | "transaction.paid" | "order.paid" => {
            "payment.paid".to_string()
        }
        _ => raw_event_type.to_string(),
    };

    let customer_email = payload
        .pointer("/data/customer/email")
        .or_else(|| payload.pointer("/data/customer_email"))
        .or_else(|| payload.pointer("/data/custom_data/customer_email"))
        .or_else(|| payload.pointer("/data/metadata/customer_email"))
        .or_else(|| payload.pointer("/data/email"))
        .or_else(|| payload.pointer("/object/customer/email"))
        .or_else(|| payload.pointer("/customer_details/email"))
        .or_else(|| payload.get("custom_field2"))
        .or_else(|| payload.get("customer_email"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());

    let price_id = payload
        .pointer("/data/metadata/price_id")
        .or_else(|| payload.pointer("/data/metadata/priceId"))
        .or_else(|| payload.pointer("/data/custom_data/price_id"))
        .or_else(|| payload.pointer("/data/price_id"))
        .or_else(|| payload.pointer("/object/metadata/price_id"))
        .or_else(|| payload.get("custom_field3"))
        .or_else(|| payload.get("price_id"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());

    let outcome = process_provider_webhook(
        &state.db,
        provider,
        &app_id,
        &event_id,
        &event_type,
        customer_email.as_deref(),
        payload,
    )
    .await?;

    if let Some(email) = customer_email.as_deref()
        && let Err(err) = crate::routes::entitlements::sync_entitlements_from_webhook(
            &state.db,
            &app_id,
            email,
            outcome.license_key.as_deref(),
            price_id.as_deref(),
            &event_id,
            &outcome.action,
        )
        .await
    {
        tracing::warn!(app_id = %app_id, error = %err, "failed to sync customer entitlements from webhook");
    }

    if outcome.action == "issued" {
        if let (Some(email), Some(key)) =
            (customer_email.as_deref(), outcome.license_key.as_deref())
        {
            if let Err(err) =
                send_license_delivery_email(&state.http, &state.config, email, &app_id, key).await
            {
                tracing::error!(app_id = %app_id, email, error = %err, "failed to send license delivery email");
                let _ = crate::services::audit::record_audit_log(
                    &state.db,
                    "billing_webhook",
                    provider.as_str(),
                    Some(&app_id),
                    "email.failed",
                    "license",
                    key,
                    json!({ "email": email, "provider": provider.as_str(), "error": err.to_string() }),
                )
                .await;
            }
            dispatch_outbound_event(
                state.db.clone(),
                state.http.clone(),
                app_id.clone(),
                "payment.succeeded".into(),
                json!({ "email": email, "licenseKey": key, "provider": provider.as_str() }),
            );
            let db_bg = state.db.clone();
            let http_bg = state.http.clone();
            let cfg_bg = state.config.clone();
            let app_bg = app_id.clone();
            let buyer_bg = email.to_string();
            let key_bg = key.to_string();
            tokio::spawn(async move {
                let row = sqlx::query(
                    r#"
                    SELECT b.email, b.notify_on_sale,
                           COALESCE(ble.gross_amount_cents, 0)::BIGINT AS gross_amount_cents,
                           COALESCE(ble.currency, 'IDR') AS currency
                    FROM projects p
                    JOIN builders b ON b.id = p.builder_id
                    LEFT JOIN billing_ledger_entries ble ON ble.license_key = $2
                    WHERE p.id = $1
                    ORDER BY ble.created_at DESC NULLS LAST
                    LIMIT 1
                    "#,
                )
                .bind(&app_bg)
                .bind(&key_bg)
                .fetch_optional(&db_bg)
                .await;
                if let Ok(Some(r)) = row
                    && r.get::<bool, _>("notify_on_sale")
                {
                    let vendor_email: String = r.get("email");
                    let amount_cents: i64 = r.get("gross_amount_cents");
                    let currency: String = r.get("currency");
                    if let Err(err) = send_vendor_sale_notification_email(
                        &http_bg,
                        &cfg_bg,
                        VendorSaleEmailParams {
                            to_email: &vendor_email,
                            app_id: &app_bg,
                            buyer_email: &buyer_bg,
                            amount_cents,
                            currency: &currency,
                            license_key: &key_bg,
                        },
                    )
                    .await
                    {
                        tracing::warn!(%err, app_id = %app_bg, "gagal mengirim notifikasi penjualan ke vendor");
                    }
                }
            });
        }
    } else if outcome.action == "revoked"
        && let Some(key) = outcome.license_key.as_deref()
    {
        dispatch_outbound_event(
            state.db.clone(),
            state.http.clone(),
            app_id.clone(),
            "license.revoked".into(),
            json!({ "licenseKey": key, "provider": provider.as_str() }),
        );
    }

    Ok(Json(
        serde_json::to_value(outcome).map_err(anyhow::Error::from)?,
    ))
}
