use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use super::signatures::BillingProvider;
use crate::{
    error::AppError,
    services::tier_guard::{PlanTier, load_platform_settings, resolve_app_owner_tier},
};

/// Computes PSP pass-through fee and Tertaut platform margin (Free: 3%, Starter: 1.5%, Indie Pro+: 0%).
pub fn compute_mor_fee_breakdown(
    gross_abs: i64,
    currency: &str,
    platform_fee_bps: i64,
) -> (i64, i64, i64) {
    if gross_abs <= 0 {
        return (0, 0, 0);
    }
    let psp_fee = match currency {
        "IDR" => ((gross_abs * 7 + 999) / 1000).max(2_500),
        _ => ((gross_abs * 29 + 999) / 1000) + 30,
    }
    .min(gross_abs);
    let platform_fee = ((gross_abs * platform_fee_bps.max(0)) + 9_999) / 10_000;
    let total_fee = (psp_fee + platform_fee).min(gross_abs);
    (psp_fee, (total_fee - psp_fee).max(0), total_fee)
}

/// Computes total MoR fee (default 3% platform margin + PSP pass-through).
pub fn compute_mor_fee_cents(gross_abs: i64, currency: &str) -> i64 {
    compute_mor_fee_breakdown(gross_abs, currency, 300).2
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

    let tier = resolve_app_owner_tier(db, app_id)
        .await
        .unwrap_or(PlanTier::Free);
    let platform_fee_bps = if tier == PlanTier::Free {
        load_platform_settings(db)
            .await
            .map(|s| s.mor_fee_bps)
            .unwrap_or_else(|_| tier.mor_platform_fee_bps())
    } else {
        tier.mor_platform_fee_bps()
    };
    let (psp_fee_abs, platform_fee_abs, fee_abs) =
        compute_mor_fee_breakdown(gross_abs, &currency, platform_fee_bps);
    let net_abs = (gross_abs - fee_abs).max(0);

    sqlx::query(
        r#"
        INSERT INTO billing_ledger_entries
            (id, app_id, provider, track, event_type, customer_email, gross_amount_cents, psp_fee_cents, platform_fee_cents, fee_cents, net_amount_cents, currency, license_key, external_event_id, is_test)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(app_id)
    .bind(provider.as_str())
    .bind(provider.track())
    .bind(event_type)
    .bind(customer_email)
    .bind(gross_abs * sign)
    .bind(psp_fee_abs * sign)
    .bind(platform_fee_abs * sign)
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
