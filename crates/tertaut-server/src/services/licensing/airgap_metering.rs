use chrono::{Duration, Utc};
use sqlx::{PgPool, Row};
use tertaut_core::{AirGapChallenge, AirGapResponse, LeaseFormat, UsageMeterBatch};
use uuid::Uuid;

use super::activation::{ActivateRequest, activate_license};
use crate::{error::AppError, services::audit::record_audit_log};

pub async fn airgap_exchange(
    db: &PgPool,
    challenge_token: &str,
    format: Option<LeaseFormat>,
) -> Result<String, AppError> {
    let challenge = AirGapChallenge::decode_token(challenge_token)?;

    let now = Utc::now();
    if challenge.created_at < now - Duration::hours(24)
        || challenge.created_at > now + Duration::minutes(5)
    {
        return Err(AppError::Forbidden(
            "airgap challenge token expired or invalid timestamp".into(),
        ));
    }

    let app_id: String =
        sqlx::query_scalar("SELECT app_id FROM licenses WHERE license_key = $1 LIMIT 1")
            .bind(challenge.license_key.trim())
            .fetch_optional(db)
            .await?
            .ok_or_else(|| AppError::NotFound("license key not found".into()))?;

    let expected_product_id = Uuid::new_v5(&Uuid::NAMESPACE_OID, app_id.as_bytes());
    if challenge.product_id != expected_product_id {
        return Err(AppError::Forbidden(
            "airgap challenge product_id mismatch".into(),
        ));
    }

    let nonce_inserted = sqlx::query(
        "INSERT INTO airgap_used_nonces (challenge_id, app_id) VALUES ($1, $2) ON CONFLICT (challenge_id) DO NOTHING",
    )
    .bind(challenge.challenge_id.to_string())
    .bind(&app_id)
    .execute(db)
    .await?
    .rows_affected();

    if nonce_inserted == 0 {
        return Err(AppError::Conflict(
            "airgap challenge token already redeemed".into(),
        ));
    }

    let activated = activate_license(
        db,
        ActivateRequest {
            license_key: challenge.license_key,
            hwid_hash: Some(challenge.hwid),
            domain: None,
            device_name: Some("airgap-device".into()),
            format: Some(format.unwrap_or(LeaseFormat::Json)),
        },
        None,
    )
    .await?;

    let resp = AirGapResponse {
        challenge_id: challenge.challenge_id,
        nonce: challenge.nonce,
        lease: activated.signed_lease,
    };
    Ok(resp.encode_token()?)
}

pub async fn sync_metering_batch(
    db: &PgPool,
    batch: UsageMeterBatch,
    provided_license_key: Option<&str>,
) -> Result<usize, AppError> {
    let mut inserted = 0usize;
    for ev in batch.events {
        let uuid_str = ev.license_id.to_string();
        let prefixed = format!("lic_{uuid_str}");

        let license_row = if let Some(key) = provided_license_key {
            sqlx::query(
                "SELECT id, app_id, customer_email, status FROM licenses WHERE license_key = $1 LIMIT 1",
            )
            .bind(key.trim())
            .fetch_optional(db)
            .await?
        } else {
            sqlx::query(
                "SELECT id, app_id, customer_email, status FROM licenses WHERE id = $1 OR id = $2 OR lease_uuid = $3 LIMIT 1",
            )
            .bind(&uuid_str)
            .bind(&prefixed)
            .bind(ev.license_id)
            .fetch_optional(db)
            .await?
        };

        let Some(r) = license_row else {
            return Err(AppError::Unauthorized(
                "unknown licenseId in metering batch".into(),
            ));
        };
        let status: String = r.get("status");
        if status != "ACTIVE" {
            return Err(AppError::Forbidden(
                "cannot sync metering for inactive license".into(),
            ));
        }

        let lic_id: String = r.get("id");
        let app_id: String = r.get("app_id");
        let customer_email: String = r.get("customer_email");
        let id = format!("mtr_{}", Uuid::now_v7());

        let res = sqlx::query(
            r#"
            INSERT INTO usage_metering_records (id, event_id, license_id, app_id, hwid_hash, metric_key, delta, recorded_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (event_id) DO NOTHING
            "#,
        )
        .bind(&id)
        .bind(ev.event_id)
        .bind(&lic_id)
        .bind(&app_id)
        .bind(&ev.hwid)
        .bind(&ev.metric_key)
        .bind(ev.delta)
        .bind(ev.recorded_at)
        .execute(db)
        .await?;

        if res.rows_affected() > 0 && ev.delta > 0 {
            let new_bal: Option<i64> = sqlx::query_scalar(
                r#"
                UPDATE credit_wallets
                SET balance_credits = GREATEST(0, balance_credits - $3),
                    updated_at = NOW()
                WHERE app_id = $1 AND customer_email = $2
                RETURNING balance_credits
                "#,
            )
            .bind(&app_id)
            .bind(&customer_email)
            .bind(ev.delta)
            .fetch_optional(db)
            .await?;

            if let Some(bal) = new_bal {
                let _ = record_audit_log(
                    db,
                    "metering",
                    &lic_id,
                    Some(&app_id),
                    "wallet.metering_deduct",
                    "credit_wallet",
                    &customer_email,
                    serde_json::json!({
                        "metricKey": ev.metric_key,
                        "delta": ev.delta,
                        "balanceAfter": bal,
                        "eventId": ev.event_id,
                    }),
                )
                .await;
            }
        }

        inserted += res.rows_affected() as usize;
    }
    Ok(inserted)
}
