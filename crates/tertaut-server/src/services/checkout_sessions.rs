use hmac::{Hmac, Mac};
use sha2::Sha256;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{error::AppError, services::billing_connectors::constant_time_eq};

/// Lifetime of a checkout ticket and of a PENDING session before it reads as EXPIRED.
pub const CHECKOUT_TTL_SECS: i64 = 45 * 60;

type HmacSha256 = Hmac<Sha256>;

fn sign(secret: &str, transaction_id: &str, exp: i64) -> String {
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(format!("checkout:{transaction_id}:{exp}").as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Ticket format: `<unix_expiry>.<hex_hmac>`.
pub fn issue_ticket(secret: &str, transaction_id: &str, now: i64) -> String {
    let exp = now + CHECKOUT_TTL_SECS;
    format!("{exp}.{}", sign(secret, transaction_id, exp))
}

pub fn verify_ticket(secret: &str, transaction_id: &str, ticket: &str, now: i64) -> bool {
    let Some((exp_raw, mac)) = ticket.split_once('.') else {
        return false;
    };
    let Ok(exp) = exp_raw.parse::<i64>() else {
        return false;
    };
    if exp < now {
        return false;
    }
    constant_time_eq(sign(secret, transaction_id, exp).as_bytes(), mac.as_bytes())
}

pub struct NewCheckoutSession<'a> {
    pub transaction_id: Option<String>,
    pub app_id: &'a str,
    pub customer_email: &'a str,
    pub price_id: Option<&'a str>,
    pub amount_cents: i64,
    pub currency: &'a str,
    pub provider: Option<&'a str>,
    pub checkout_url: Option<&'a str>,
    pub mode: &'a str,
}

/// Persists a PENDING session and returns `(transaction_id, ticket)`.
pub async fn create_checkout_session(
    db: &PgPool,
    secret: &str,
    s: NewCheckoutSession<'_>,
) -> Result<(String, String), AppError> {
    let transaction_id = s
        .transaction_id
        .unwrap_or_else(|| format!("trt_{}", Uuid::now_v7()));
    sqlx::query(
        r#"
        INSERT INTO checkout_sessions
            (id, app_id, customer_email, price_id, amount_cents, currency, provider, checkout_url, mode)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(&transaction_id)
    .bind(s.app_id)
    .bind(s.customer_email.to_ascii_lowercase())
    .bind(s.price_id)
    .bind(s.amount_cents)
    .bind(s.currency)
    .bind(s.provider)
    .bind(s.checkout_url)
    .bind(s.mode)
    .execute(db)
    .await?;
    let ticket = issue_ticket(secret, &transaction_id, chrono::Utc::now().timestamp());
    Ok((transaction_id, ticket))
}

/// Marks the newest PENDING session for this buyer as PAID. Best effort: a missing
/// session (e.g. a webhook for a purchase made on the hosted page) is not an error.
pub async fn mark_checkout_session_paid(
    db: &PgPool,
    app_id: &str,
    customer_email: &str,
    license_key: &str,
) {
    let res = sqlx::query(
        r#"
        UPDATE checkout_sessions
        SET status = 'PAID', license_key = $3, paid_at = NOW()
        WHERE id = (
            SELECT id FROM checkout_sessions
            WHERE app_id = $1 AND customer_email = $2 AND status = 'PENDING'
            ORDER BY created_at DESC
            LIMIT 1
        )
        "#,
    )
    .bind(app_id)
    .bind(customer_email.to_ascii_lowercase())
    .bind(license_key)
    .execute(db)
    .await;
    if let Err(err) = res {
        tracing::warn!(app_id, error = %err, "failed to mark checkout session paid");
    }
}

pub async fn mark_checkout_session_paid_by_id(
    db: &PgPool,
    transaction_id: &str,
    app_id: &str,
    customer_email: &str,
    license_key: &str,
) {
    let result = sqlx::query(
        r#"
        UPDATE checkout_sessions
        SET status = 'PAID', license_key = $4, paid_at = NOW()
        WHERE id = $1 AND app_id = $2 AND customer_email = $3 AND status = 'PENDING'
        "#,
    )
    .bind(transaction_id)
    .bind(app_id)
    .bind(customer_email.to_ascii_lowercase())
    .bind(license_key)
    .execute(db)
    .await;
    if let Err(error) = result {
        tracing::warn!(transaction_id, app_id, error = %error, "failed to mark exact checkout session paid");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticket_roundtrip_and_tamper_checks() {
        let t = issue_ticket("secret", "trt_1", 1_000);
        assert!(verify_ticket("secret", "trt_1", &t, 1_000));
        assert!(!verify_ticket("secret", "trt_2", &t, 1_000));
        assert!(!verify_ticket("other", "trt_1", &t, 1_000));
        assert!(!verify_ticket(
            "secret",
            "trt_1",
            &t,
            1_000 + CHECKOUT_TTL_SECS + 1
        ));
        assert!(!verify_ticket("secret", "trt_1", "garbage", 1_000));
        assert!(!verify_ticket(
            "secret",
            "trt_1",
            "9999999999.deadbeef",
            1_000
        ));
    }
}
