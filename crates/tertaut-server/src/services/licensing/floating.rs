use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FloatingHeartbeatRequest {
    pub license_key: String,
    pub hwid_hash: String,
    pub lease_key: Option<String>,
    pub device_name: Option<String>,
    pub ttl_seconds: Option<i64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FloatingLeaseResponse {
    pub active: bool,
    pub lease_id: String,
    pub lease_key: String,
    pub expires_at: DateTime<Utc>,
}

pub async fn floating_heartbeat(
    db: &PgPool,
    req: FloatingHeartbeatRequest,
    ip_address: Option<String>,
) -> Result<FloatingLeaseResponse, AppError> {
    let mut tx = db.begin().await?;

    let row = sqlx::query(
        "SELECT id, app_id, status, max_seats, expires_at, license_type FROM licenses WHERE license_key = $1 LIMIT 1 FOR UPDATE",
    )
    .bind(req.license_key.trim())
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("license key not found".into()))?;

    let status: String = row.get("status");
    if status != "ACTIVE" {
        return Err(AppError::Forbidden("license is not active".into()));
    }
    if let Some(exp) = row.get::<Option<DateTime<Utc>>, _>("expires_at")
        && Utc::now() > exp
    {
        return Err(AppError::Forbidden("license has expired".into()));
    }

    let license_id: String = row.get("id");
    let max_seats: i32 = row.get("max_seats");
    let current_type: String = row.get("license_type");
    if current_type == "node_locked" {
        sqlx::query("UPDATE licenses SET license_type = 'floating' WHERE id = $1")
            .bind(&license_id)
            .execute(&mut *tx)
            .await?;
    }
    let ttl = req.ttl_seconds.unwrap_or(300).clamp(30, 86_400);
    let expires_at = Utc::now() + Duration::seconds(ttl);

    sqlx::query("DELETE FROM license_leases WHERE license_id = $1 AND expires_at < NOW()")
        .bind(&license_id)
        .execute(&mut *tx)
        .await?;

    if let Some(existing) = sqlx::query(
        "SELECT id, lease_key FROM license_leases WHERE license_id = $1 AND hwid_hash = $2 LIMIT 1",
    )
    .bind(&license_id)
    .bind(&req.hwid_hash)
    .fetch_optional(&mut *tx)
    .await?
    {
        let lease_id: String = existing.get("id");
        let existing_key: String = existing.get("lease_key");
        if let Some(provided) = &req.lease_key
            && provided != &existing_key
        {
            return Err(AppError::Forbidden("invalid floating lease_key".into()));
        }
        sqlx::query(
            "UPDATE license_leases SET last_heartbeat_at = NOW(), expires_at = $2, ip_address = COALESCE($3, ip_address) WHERE id = $1",
        )
        .bind(&lease_id)
        .bind(expires_at)
        .bind(&ip_address)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;
        return Ok(FloatingLeaseResponse {
            active: true,
            lease_id,
            lease_key: existing_key,
            expires_at,
        });
    }

    let active_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM license_leases WHERE license_id = $1")
            .bind(&license_id)
            .fetch_one(&mut *tx)
            .await?;

    if active_count >= i64::from(max_seats) {
        return Err(AppError::Conflict(format!(
            "all floating seats in use ({active_count}/{max_seats})"
        )));
    }

    let lease_id = format!("lse_{}", Uuid::now_v7());
    let lease_key = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO license_leases (id, license_id, hwid_hash, device_name, lease_key, ip_address, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        "#,
    )
    .bind(&lease_id)
    .bind(&license_id)
    .bind(&req.hwid_hash)
    .bind(&req.device_name)
    .bind(&lease_key)
    .bind(&ip_address)
    .bind(expires_at)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(FloatingLeaseResponse {
        active: true,
        lease_id,
        lease_key,
        expires_at,
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FloatingReleaseRequest {
    pub license_key: String,
    pub hwid_hash: String,
    pub lease_key: String,
}

pub async fn floating_release(db: &PgPool, req: FloatingReleaseRequest) -> Result<bool, AppError> {
    let res = sqlx::query(
        r#"
        DELETE FROM license_leases ll
        USING licenses l
        WHERE ll.license_id = l.id
          AND l.license_key = $1
          AND ll.hwid_hash = $2
          AND ll.lease_key = $3
        "#,
    )
    .bind(req.license_key.trim())
    .bind(&req.hwid_hash)
    .bind(&req.lease_key)
    .execute(db)
    .await?;

    Ok(res.rows_affected() > 0)
}
