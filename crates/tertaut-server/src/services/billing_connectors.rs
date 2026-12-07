use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256, Sha512};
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

pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn verify_hmac_sha256_hex(secret: &str, body: &[u8], signature_hex: &str) -> bool {
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    let clean = signature_hex.trim().strip_prefix("sha256=").unwrap_or(signature_hex.trim());
    let Ok(sig_bytes) = hex::decode(clean) else {
        return false;
    };
    mac.verify_slice(&sig_bytes).is_ok()
}

pub fn verify_stripe_signature(secret: &str, body: &[u8], header_val: &str) -> bool {
    let mut timestamp: Option<&str> = None;
    let mut v1_sig: Option<&str> = None;
    for part in header_val.split(',') {
        let mut kv = part.splitn(2, '=');
        if let (Some(k), Some(v)) = (kv.next(), kv.next()) {
            match k.trim() {
                "t" => timestamp = Some(v.trim()),
                "v1" => v1_sig = Some(v.trim()),
                _ => {}
            }
        }
    }
    let (Some(ts), Some(sig)) = (timestamp, v1_sig) else {
        return false;
    };
    let mut signed_payload = Vec::with_capacity(ts.len() + 1 + body.len());
    signed_payload.extend_from_slice(ts.as_bytes());
    signed_payload.push(b'.');
    signed_payload.extend_from_slice(body);
    verify_hmac_sha256_hex(secret, &signed_payload, sig)
}

pub fn verify_midtrans_signature(secret: &str, payload: &Value) -> bool {
    let order_id = payload.get("order_id").and_then(|v| v.as_str()).unwrap_or("");
    let status_code = payload.get("status_code").and_then(|v| v.as_str()).unwrap_or("");
    let gross_amount = payload.get("gross_amount").and_then(|v| v.as_str()).unwrap_or("");
    let signature_key = payload.get("signature_key").and_then(|v| v.as_str()).unwrap_or("");
    if order_id.is_empty() || signature_key.is_empty() {
        return false;
    }
    let raw = format!("{order_id}{status_code}{gross_amount}{secret}");
    let expected = hex::encode(Sha512::digest(raw.as_bytes()));
    constant_time_eq(expected.as_bytes(), signature_key.trim().to_ascii_lowercase().as_bytes())
}

pub fn verify_provider_webhook_signature(
    provider: BillingProvider,
    secret: &str,
    headers: &axum::http::HeaderMap,
    body: &[u8],
    payload: &Value,
) -> bool {
    if let Some(sig) = headers
        .get("x-tertaut-signature")
        .or_else(|| headers.get("x-webhook-signature"))
        .and_then(|v| v.to_str().ok())
    {
        if verify_hmac_sha256_hex(secret, body, sig) {
            return true;
        }
    }

    match provider {
        BillingProvider::Xendit => headers
            .get("x-callback-token")
            .and_then(|v| v.to_str().ok())
            .map(|tok| constant_time_eq(tok.trim().as_bytes(), secret.as_bytes()))
            .unwrap_or(false),
        BillingProvider::Stripe => headers
            .get("stripe-signature")
            .and_then(|v| v.to_str().ok())
            .map(|hdr| verify_stripe_signature(secret, body, hdr))
            .unwrap_or(false),
        BillingProvider::Midtrans => verify_midtrans_signature(secret, payload),
        _ => false,
    }
}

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
        .unwrap_or(if provider.track() == "local_id" { "IDR" } else { "USD" })
        .to_ascii_uppercase();

    let fee_abs = compute_mor_fee_cents(gross_abs, &currency);
    let net_abs = (gross_abs - fee_abs).max(0);
    let gross_cents = gross_abs * sign;
    let fee_cents = fee_abs * sign;
    let net_cents = net_abs * sign;

    sqlx::query(
        r#"
        INSERT INTO billing_ledger_entries
            (id, app_id, provider, track, event_type, customer_email, gross_amount_cents, fee_cents, net_amount_cents, currency, license_key, external_event_id)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(app_id)
    .bind(provider.as_str())
    .bind(provider.track())
    .bind(event_type)
    .bind(customer_email)
    .bind(gross_cents)
    .bind(fee_cents)
    .bind(net_cents)
    .bind(&currency)
    .bind(license_key)
    .bind(external_event_id)
    .execute(db)
    .await?;

    Ok(())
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
    let project_exists: Option<String> = sqlx::query_scalar("SELECT id FROM projects WHERE id = $1")
        .bind(app_id)
        .fetch_optional(db)
        .await?;
    if project_exists.is_none() {
        return Err(AppError::NotFound(format!("produk {app_id} tidak ditemukan")));
    }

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
        let email = customer_email
            .map(str::trim)
            .filter(|s| s.contains('@'))
            .ok_or_else(|| {
                AppError::BadRequest("webhook payload missing valid customer email".into())
            })?
            .to_ascii_lowercase();

        let lic_id = format!("lic_{}", Uuid::now_v7());
        let lease_uuid = Uuid::new_v5(&Uuid::NAMESPACE_OID, lic_id.as_bytes());
        let raw_uuid = Uuid::new_v4().simple().to_string().to_uppercase();
        let license_key = format!(
            "TT-{}-{}-{}",
            &raw_uuid[0..4],
            &raw_uuid[4..8],
            &raw_uuid[8..12]
        );

        sqlx::query(
            r#"
            INSERT INTO licenses (id, app_id, mode, license_key, customer_email, status, max_seats, license_type, lease_uuid, external_event_id)
            VALUES ($1, $2, 'live', $3, $4, 'ACTIVE', 3, 'node_locked', $5, $6)
            "#,
        )
        .bind(&lic_id)
        .bind(app_id)
        .bind(&license_key)
        .bind(&email)
        .bind(lease_uuid)
        .bind(external_event_id)
        .execute(db)
        .await?;

        record_ledger_entry(
            db,
            app_id,
            provider,
            event_type,
            &email,
            &payload,
            &license_key,
            1,
            external_event_id,
        )
        .await?;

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
        if let Some(email) = customer_email.map(str::trim).filter(|s| !s.is_empty()) {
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
                    app_id,
                    provider,
                    event_type,
                    email,
                    &payload,
                    &key,
                    -1,
                    external_event_id,
                )
                .await?;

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
        assert_eq!(compute_mor_fee_cents(299_000, "IDR"), 14_950);
        assert_eq!(compute_mor_fee_cents(2_900, "USD"), 145);
    }
}
