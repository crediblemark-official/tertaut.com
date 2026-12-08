use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use super::signatures::BillingProvider;
use crate::error::AppError;

/// Computes Tertaut MoR platform & gateway fee (5% flat + floor) so ledger net balances are accurate.
pub fn compute_mor_fee_cents(gross_abs: i64, currency: &str) -> i64 {
    if gross_abs <= 0 {
        return 0;
    }
    let pct_5 = (gross_abs * 5 + 99) / 100;
    let floor = match currency {
        "IDR" => 2_500,
        _ => 50,
    };
    pct_5.max(floor).min(gross_abs)
}

pub async fn record_ledger_entry(
    db: &PgPool,
    app_id: &str,
    provider: BillingProvider,
    event_type: &str,
    customer_email: &str,
    payload: &Value,
    license_key: &str,
    sign: i64,
    external_event_id: &str,
    is_test: bool,
) -> Result<(), AppError> {
    let gross_abs = payload
        .pointer("/data/amount")
        .or_else(|| payload.get("amount"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0)
        .abs();
    let currency = payload
        .pointer("/data/currency")
        .or_else(|| payload.get("currency"))
        .and_then(|v| v.as_str())
        .unwrap_or(if provider.track() == "local_id" {
            "IDR"
        } else {
            "USD"
        })
        .to_ascii_uppercase();

    let fee_abs = compute_mor_fee_cents(gross_abs, &currency);
    let net_abs = (gross_abs - fee_abs).max(0);

    sqlx::query(
        r#"
        INSERT INTO billing_ledger_entries
            (id, app_id, provider, track, event_type, customer_email, gross_amount_cents, fee_cents, net_amount_cents, currency, license_key, external_event_id, is_test)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(app_id)
    .bind(provider.as_str())
    .bind(provider.track())
    .bind(event_type)
    .bind(customer_email)
    .bind(gross_abs * sign)
    .bind(fee_abs * sign)
    .bind(net_abs * sign)
    .bind(&currency)
    .bind(license_key)
    .bind(external_event_id)
    .bind(is_test)
    .execute(db)
    .await?;

    Ok(())
}
