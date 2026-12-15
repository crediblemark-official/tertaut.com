pub mod ledger;
pub mod polar_platform;
pub mod signatures;

use serde::Serialize;
use serde_json::Value;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{error::AppError, services::audit::record_audit_log};
pub use ledger::{
    LedgerEntryInput, compute_mor_fee_breakdown, compute_mor_fee_cents,
    compute_mor_fee_for_channel, record_ledger_entry, resolve_xendit_channel_rule,
};
pub use polar_platform::{
    PolarClient, create_polar_checkout, create_polar_managed_checkout,
    ensure_polar_managed_product, ensure_polar_product, get_polar_checkout_paid, polar_plan_spec,
};
pub use signatures::{
    BillingProvider, constant_time_eq, verify_hmac_sha256_hex, verify_midtrans_signature,
    verify_paddle_signature, verify_polar_signature, verify_provider_webhook_signature,
    verify_stripe_signature,
};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookOutcome {
    pub accepted: bool,
    pub deduplicated: bool,
    pub action: String,
    pub license_key: Option<String>,
}

pub struct ProviderWebhookInput<'a> {
    pub provider: BillingProvider,
    pub app_id: &'a str,
    pub external_event_id: &'a str,
    pub mode: &'a str,
    pub event_type: &'a str,
    pub customer_email: Option<&'a str>,
    pub payload: Value,
}

pub async fn process_provider_webhook(
    db: &PgPool,
    input: ProviderWebhookInput<'_>,
) -> Result<WebhookOutcome, AppError> {
    let ProviderWebhookInput {
        provider,
        app_id,
        external_event_id,
        mode,
        event_type,
        customer_email,
        payload,
    } = input;
    let project_exists: Option<String> =
        sqlx::query_scalar("SELECT id FROM projects WHERE id = $1")
            .bind(app_id)
            .fetch_optional(db)
            .await?;
    if project_exists.is_none() {
        return Err(AppError::NotFound(format!(
            "produk {app_id} tidak ditemukan"
        )));
    }

    let is_test = mode == "test";
    let ev_id = format!("wev_{}", Uuid::now_v7());
    let inserted = sqlx::query(
        r#"
        INSERT INTO billing_webhook_events (id, provider, external_event_id, event_type, payload)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (provider, external_event_id) DO NOTHING
        "#,
    )
    .bind(&ev_id)
    .bind(provider.as_str())
    .bind(external_event_id)
    .bind(event_type)
    .bind(&payload)
    .execute(db)
    .await?
    .rows_affected();

    if inserted == 0 {
        return Ok(WebhookOutcome {
            accepted: true,
            deduplicated: true,
            action: "ignored_duplicate".into(),
            license_key: None,
        });
    }

    let license_mode = if is_test { "test" } else { "live" };

    let normalized = event_type.to_ascii_lowercase();
    if normalized.contains("paid")
        || normalized.contains("completed")
        || normalized.contains("succeeded")
    {
        let email = customer_email
            .map(str::trim)
            .filter(|s| s.contains('@'))
            .ok_or_else(|| {
                AppError::BadRequest("webhook payload missing valid customer email".into())
            })?
            .to_ascii_lowercase();

        let requested_price_id = payload
            .pointer("/data/metadata/priceId")
            .or_else(|| payload.pointer("/metadata/priceId"))
            .or_else(|| payload.pointer("/data/product_price_id"))
            .or_else(|| payload.get("priceId"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let price_row = if let Some(pid) = requested_price_id {
            sqlx::query(
                "SELECT max_seats, license_type, features, credits_grant FROM product_prices WHERE id = $1 AND app_id = $2 AND active = TRUE LIMIT 1",
            )
            .bind(pid)
            .bind(app_id)
            .fetch_optional(db)
            .await?
        } else {
            sqlx::query(
                "SELECT max_seats, license_type, features, credits_grant FROM product_prices WHERE app_id = $1 AND active = TRUE ORDER BY created_at ASC LIMIT 1",
            )
            .bind(app_id)
            .fetch_optional(db)
            .await?
        };

        let (max_seats, license_type, features, credits_grant) = if let Some(r) = price_row {
            (
                r.get::<i32, _>("max_seats").max(1),
                r.get::<String, _>("license_type"),
                r.get::<Value, _>("features"),
                r.get::<Option<i64>, _>("credits_grant"),
            )
        } else {
            (1i32, "node_locked".to_string(), serde_json::json!({}), None)
        };

        let lic_id = format!("lic_{}", Uuid::now_v7());
        let lease_uuid = Uuid::new_v5(&Uuid::NAMESPACE_OID, lic_id.as_bytes());
        let raw_uuid = Uuid::new_v4().simple().to_string().to_uppercase();
        let license_key = if is_test {
            format!("TT-TEST-{}-{}", &raw_uuid[0..4], &raw_uuid[4..8])
        } else {
            format!(
                "TT-{}-{}-{}",
                &raw_uuid[0..4],
                &raw_uuid[4..8],
                &raw_uuid[8..12]
            )
        };

        sqlx::query(
            r#"
            INSERT INTO licenses (id, app_id, mode, license_key, customer_email, status, max_seats, license_type, features, lease_uuid, external_event_id)
            VALUES ($1, $2, $10, $3, $4, 'ACTIVE', $5, $6, $7, $8, $9)
            "#,
        )
        .bind(&lic_id)
        .bind(app_id)
        .bind(&license_key)
        .bind(&email)
        .bind(max_seats)
        .bind(&license_type)
        .bind(&features)
        .bind(lease_uuid)
        .bind(external_event_id)
        .bind(license_mode)
        .execute(db)
        .await?;

        if let Some(credits) = credits_grant.filter(|&c| c > 0) {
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
            .bind(credits)
            .execute(db)
            .await;
        }

        record_ledger_entry(
            db,
            LedgerEntryInput {
                app_id,
                provider,
                event_type,
                customer_email: &email,
                payload: &payload,
                license_key: &license_key,
                sign: 1,
                external_event_id,
                is_test,
            },
        )
        .await?;

        let _ = record_audit_log(
            db,
            ("billing_webhook", provider.as_str()),
            Some(app_id),
            "license.auto_issued",
            "license",
            &lic_id,
            serde_json::json!({
                "track": provider.track(),
                "event": event_type,
                "externalEventId": external_event_id
            }),
        )
        .await;

        let transaction_id = payload
            .pointer("/data/object/metadata/transaction_id")
            .or_else(|| payload.pointer("/data/metadata/transaction_id"))
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty());
        if let Some(transaction_id) = transaction_id {
            crate::services::checkout_sessions::mark_checkout_session_paid_by_id(
                db,
                transaction_id,
                app_id,
                &email,
                &license_key,
            )
            .await;
        } else {
            crate::services::checkout_sessions::mark_checkout_session_paid(
                db,
                app_id,
                &email,
                &license_key,
            )
            .await;
        }

        return Ok(WebhookOutcome {
            accepted: true,
            deduplicated: false,
            action: "issued".into(),
            license_key: Some(license_key),
        });
    }

    if (normalized.contains("refund")
        || normalized.contains("chargeback")
        || normalized.contains("cancel")
        || normalized.contains("revoked")
        || normalized.contains("dispute"))
        && let Some(email) = customer_email.map(str::trim).filter(|s| !s.is_empty())
    {
        let row = sqlx::query(
            r#"
                UPDATE licenses
                SET status = 'REVOKED', updated_at = NOW()
                WHERE id = (
                    SELECT id FROM licenses
                    WHERE app_id = $1 AND LOWER(customer_email) = LOWER($2) AND status = 'ACTIVE'
                    ORDER BY created_at DESC
                    LIMIT 1
                )
                RETURNING id, license_key
                "#,
        )
        .bind(app_id)
        .bind(email)
        .fetch_optional(db)
        .await?;

        if let Some(r) = row {
            let lic_id: String = r.get("id");
            let key: String = r.get("license_key");
            record_ledger_entry(
                db,
                LedgerEntryInput {
                    app_id,
                    provider,
                    event_type,
                    customer_email: email,
                    payload: &payload,
                    license_key: &key,
                    sign: -1,
                    external_event_id,
                    is_test,
                },
            )
            .await?;
            let _ = record_audit_log(
                db,
                ("billing_webhook", provider.as_str()),
                Some(app_id),
                "license.auto_revoked",
                "license",
                &lic_id,
                serde_json::json!({ "event": event_type, "externalEventId": external_event_id }),
            )
            .await;
            return Ok(WebhookOutcome {
                accepted: true,
                deduplicated: false,
                action: "revoked".into(),
                license_key: Some(key),
            });
        }
    }

    Ok(WebhookOutcome {
        accepted: true,
        deduplicated: false,
        action: "recorded".into(),
        license_key: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    #[test]
    fn dual_track_provider_classification_and_hmac() {
        assert_eq!(BillingProvider::Mayar.track(), "local_id");
        assert_eq!(BillingProvider::Xendit.track(), "local_id");
        assert_eq!(BillingProvider::Polar.track(), "global");
        assert_eq!(BillingProvider::Creem.track(), "global");

        let body = br#"{"id":"evt_1","type":"payment.completed"}"#;
        let secret = "whsec_test_123";
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(body);
        let sig = hex::encode(mac.finalize().into_bytes());
        assert!(verify_hmac_sha256_hex(secret, body, &sig));
        assert!(!verify_hmac_sha256_hex(secret, body, "deadbeef"));
        assert_eq!(compute_mor_fee_cents(299_000, "IDR"), 13_970);
        assert_eq!(compute_mor_fee_cents(2_900, "USD"), 202);

        let sched = crate::services::tier_guard::XenditFeeSchedule::default();
        // QRIS 100k: (700 + 4000) * 1.11 = 5,217
        let (qris_psp, _, _) = compute_mor_fee_for_channel(100_000, "IDR", 0, Some("qris"), &sched);
        assert_eq!(qris_psp, 5_217);
        // VA 100k: (9000 + 4000) * 1.11 = 14,430
        let (va_psp, _, _) = compute_mor_fee_for_channel(100_000, "IDR", 0, Some("va"), &sched);
        assert_eq!(va_psp, 14_430);
    }
}
