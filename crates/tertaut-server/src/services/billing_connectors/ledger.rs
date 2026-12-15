use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use super::signatures::BillingProvider;
use crate::{
    error::AppError,
    services::tier_guard::{
        ChannelFeeRule, PlanTier, XenditFeeSchedule, load_platform_settings, resolve_app_owner_tier,
    },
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
    // Cover Xendit IDR channel fees + 11% PPN (VA ~Rp 4.440, QRIS 0.777%, E-Wallet ~1.5%+).
    let psp_fee = match currency {
        "IDR" => ((gross_abs * 15 + 999) / 1000).max(5_000),
        _ => ((gross_abs * 29 + 999) / 1000) + 30,
    }
    .min(gross_abs);
    let platform_fee = ((gross_abs * platform_fee_bps.max(0)) + 9_999) / 10_000;
    let total_fee = (psp_fee + platform_fee).min(gross_abs);
    (psp_fee, (total_fee - psp_fee).max(0), total_fee)
}

pub fn resolve_xendit_channel_rule<'a>(
    channel: &str,
    schedule: &'a XenditFeeSchedule,
) -> Option<&'a ChannelFeeRule> {
    let ch = channel.trim().to_ascii_lowercase();
    if ch.is_empty() {
        return None;
    }
    if ch.contains("qris") || ch.contains("qr") {
        Some(&schedule.qris)
    } else if ch == "va" || ch.contains("virtual") || ch.contains("bank") {
        Some(&schedule.va)
    } else if ch.contains("ewallet")
        || ch.contains("ovo")
        || ch.contains("dana")
        || ch.contains("gopay")
        || ch.contains("shopee")
        || ch.contains("linkaja")
    {
        Some(&schedule.ewallet)
    } else if ch.contains("retail") || ch.contains("alfa") || ch.contains("indo") {
        Some(&schedule.retail)
    } else if ch.contains("card") || ch.contains("credit") || ch.contains("debit") {
        Some(&schedule.card)
    } else {
        None
    }
}

/// Computes PSP pass-through fee and platform margin using an editable Xendit channel fee schedule.
pub fn compute_mor_fee_for_channel(
    gross_abs: i64,
    currency: &str,
    platform_fee_bps: i64,
    channel: Option<&str>,
    schedule: &XenditFeeSchedule,
) -> (i64, i64, i64) {
    if gross_abs <= 0 {
        return (0, 0, 0);
    }
    if currency.eq_ignore_ascii_case("IDR")
        && let Some(rule) = channel.and_then(|c| resolve_xendit_channel_rule(c, schedule))
    {
        let mdr = ((gross_abs * rule.mdr_bps.max(0)) + 9_999) / 10_000;
        let pre_vat = mdr + rule.fixed_fee_idr.max(0) + rule.processing_fee_idr.max(0);
        let psp_fee =
            (((pre_vat * (10_000 + rule.vat_bps.max(0))) + 9_999) / 10_000).min(gross_abs);
        let platform_fee = ((gross_abs * platform_fee_bps.max(0)) + 9_999) / 10_000;
        let total_fee = (psp_fee + platform_fee).min(gross_abs);
        return (psp_fee, (total_fee - psp_fee).max(0), total_fee);
    }
    compute_mor_fee_breakdown(gross_abs, currency, platform_fee_bps)
}

/// Computes total MoR fee (default 3% platform margin + PSP pass-through).
pub fn compute_mor_fee_cents(gross_abs: i64, currency: &str) -> i64 {
    compute_mor_fee_breakdown(gross_abs, currency, 300).2
}

pub struct LedgerEntryInput<'a> {
    pub app_id: &'a str,
    pub provider: BillingProvider,
    pub event_type: &'a str,
    pub customer_email: &'a str,
    pub payload: &'a Value,
    pub license_key: &'a str,
    pub sign: i64,
    pub external_event_id: &'a str,
    pub is_test: bool,
}

pub async fn record_ledger_entry(db: &PgPool, entry: LedgerEntryInput<'_>) -> Result<(), AppError> {
    let LedgerEntryInput {
        app_id,
        provider,
        event_type,
        customer_email,
        payload,
        license_key,
        sign,
        external_event_id,
        is_test,
    } = entry;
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
    let settings = load_platform_settings(db).await.unwrap_or_default();
    let platform_fee_bps = if tier == PlanTier::Free {
        settings.mor_fee_bps
    } else {
        tier.mor_platform_fee_bps()
    };
    let channel = payload
        .pointer("/data/payment_method")
        .or_else(|| payload.pointer("/data/channel_code"))
        .or_else(|| payload.get("payment_method"))
        .and_then(|v| v.as_str());
    let (psp_fee_abs, platform_fee_abs, fee_abs) = compute_mor_fee_for_channel(
        gross_abs,
        &currency,
        platform_fee_bps,
        channel,
        &settings.xendit_fee_schedule,
    );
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
