use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Sha256;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{error::AppError, services::audit::record_audit_log};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BillingProvider {
    Mayar,
    Xendit,
    Midtrans,
    Stripe,
    Polar,
    Paddle,
    Creem,
}

impl BillingProvider {
    pub fn parse(raw: &str) -> Result<Self, AppError> {
        match raw.to_ascii_lowercase().as_str() {
            "mayar" => Ok(Self::Mayar),
            "xendit" => Ok(Self::Xendit),
            "midtrans" => Ok(Self::Midtrans),
            "stripe" => Ok(Self::Stripe),
            "polar" => Ok(Self::Polar),
            "paddle" => Ok(Self::Paddle),
            "creem" => Ok(Self::Creem),
            _ => Err(AppError::BadRequest(format!("unsupported billing provider: {raw}"))),
        }
    }

    pub fn track(self) -> &'static str {
        match self {
            Self::Mayar | Self::Xendit | Self::Midtrans => "local_id",
            Self::Stripe | Self::Polar | Self::Paddle | Self::Creem => "global",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mayar => "mayar",
            Self::Xendit => "xendit",
            Self::Midtrans => "midtrans",
            Self::Stripe => "stripe",
            Self::Polar => "polar",
            Self::Paddle => "paddle",
            Self::Creem => "creem",
        }
    }
}

pub fn verify_hmac_sha256_hex(secret: &str, body: &[u8], signature_hex: &str) -> bool {
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    let Ok(sig_bytes) = hex::decode(signature_hex.trim()) else {
        return false;
    };
    mac.verify_slice(&sig_bytes).is_ok()
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookOutcome {
    pub accepted: bool,
    pub deduplicated: bool,
    pub action: String,
    pub license_key: Option<String>,
}

async fn record_ledger_entry(
    db: &PgPool,
    app_id: &str,
    provider: BillingProvider,
    event_type: &str,
    customer_email: &str,
    payload: &Value,
    license_key: &str,
    sign: i64,
    external_event_id: &str,
) {
    let gross_cents = payload
        .pointer("/data/amount")
        .or_else(|| payload.get("amount"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0)
        .abs()
        * sign;
    let currency = payload
        .pointer("/data/currency")
        .or_else(|| payload.get("currency"))
        .and_then(|v| v.as_str())
        .unwrap_or(if provider.track() == "local_id" { "IDR" } else { "USD" })
        .to_ascii_uppercase();

    let _ = sqlx::query(
        r#"
        INSERT INTO billing_ledger_entries
            (id, app_id, provider, track, event_type, customer_email, gross_amount_cents, fee_cents, net_amount_cents, currency, license_key, external_event_id)
        VALUES ($1, $2, $3, $4, $5, $6, $7, 0, $7, $8, $9, $10)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(app_id)
    .bind(provider.as_str())
    .bind(provider.track())
    .bind(event_type)
    .bind(customer_email)
    .bind(gross_cents)
    .bind(&currency)
    .bind(license_key)
    .bind(external_event_id)
    .execute(db)
    .await;
}

pub async fn process_provider_webhook(
    db: &PgPool,
    provider: BillingProvider,
    app_id: &str,
    external_event_id: &str,
    event_type: &str,
    customer_email: Option<&str>,
    payload: Value,
) -> Result<WebhookOutcome, AppError> {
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

    let normalized = event_type.to_ascii_lowercase();
    if normalized.contains("paid")
        || normalized.contains("completed")
        || normalized.contains("succeeded")
        || normalized.contains("created")
    {
        let email = customer_email.unwrap_or("customer@example.com");
        let lic_id = format!("lic_{}", Uuid::now_v7());
        let raw_uuid = Uuid::new_v4().simple().to_string().to_uppercase();
        let license_key = format!(
            "TT-{}-{}-{}",
            &raw_uuid[0..4],
            &raw_uuid[4..8],
            &raw_uuid[8..12]
        );

        sqlx::query(
            r#"
            INSERT INTO licenses (id, app_id, mode, license_key, customer_email, status, max_seats, license_type)
            VALUES ($1, $2, 'live', $3, $4, 'ACTIVE', 3, 'node_locked')
            "#,
        )
        .bind(&lic_id)
        .bind(app_id)
        .bind(&license_key)
        .bind(email)
        .execute(db)
        .await?;

        record_ledger_entry(
            db,
            app_id,
            provider,
            event_type,
            email,
            &payload,
            &license_key,
            1,
            external_event_id,
        )
        .await;

        let _ = record_audit_log(
            db,
            "billing_webhook",
            provider.as_str(),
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

        return Ok(WebhookOutcome {
            accepted: true,
            deduplicated: false,
            action: "issued".into(),
            license_key: Some(license_key),
        });
    }

    if normalized.contains("refund")
        || normalized.contains("chargeback")
        || normalized.contains("cancel")
        || normalized.contains("revoked")
        || normalized.contains("dispute")
    {
        if let Some(email) = customer_email {
            let row = sqlx::query(
                "UPDATE licenses SET status = 'REVOKED', updated_at = NOW() WHERE app_id = $1 AND customer_email = $2 AND status = 'ACTIVE' RETURNING id, license_key",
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
                    app_id,
                    provider,
                    event_type,
                    email,
                    &payload,
                    &key,
                    -1,
                    external_event_id,
                )
                .await;

                let _ = record_audit_log(
                    db,
                    "billing_webhook",
                    provider.as_str(),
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

    #[test]
    fn dual_track_provider_classification_and_hmac() {
        assert_eq!(BillingProvider::Mayar.track(), "local_id");
        assert_eq!(BillingProvider::Xendit.track(), "local_id");
        assert_eq!(BillingProvider::Polar.track(), "global");
        assert_eq!(BillingProvider::Creem.track(), "global");

        let body = br#"{"id":"evt_1","type":"payment.completed"}"#;
        let secret = "whsec_test_123";
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(body);
        let sig = hex::encode(mac.finalize().into_bytes());
        assert!(verify_hmac_sha256_hex(secret, body, &sig));
        assert!(!verify_hmac_sha256_hex(secret, body, "deadbeef"));
    }
}
