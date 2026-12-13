use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{error::AppError, services::audit::record_audit_log};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IssueLicenseRequest {
    pub app_id: String,
    pub customer_email: String,
    pub license_type: Option<String>,
    pub max_seats: Option<i32>,
    pub grace_period_days: Option<i32>,
    pub domain_binding: Option<String>,
    pub expires_in_days: Option<i64>,
    pub maintenance_days: Option<i64>,
    pub features: Option<serde_json::Value>,
    #[serde(default)]
    pub mode: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateLicenseRequest {
    pub status: Option<String>,
    pub max_seats: Option<i32>,
    pub extend_days: Option<i64>,
    pub domain_binding: Option<String>,
    pub features: Option<serde_json::Value>,
}

pub async fn issue_license(
    db: &PgPool,
    req: IssueLicenseRequest,
) -> Result<serde_json::Value, AppError> {
    let val = insert_license_with_executor(db, &req).await?;
    let lic_id = val.get("id").and_then(|v| v.as_str()).unwrap_or("");
    let license_type = val
        .get("licenseType")
        .and_then(|v| v.as_str())
        .unwrap_or("node_locked");
    let max_seats = val.get("maxSeats").and_then(|v| v.as_i64()).unwrap_or(3);
    let mode = val.get("mode").and_then(|v| v.as_str()).unwrap_or("live");
    let _ = record_audit_log(
        db,
        "vendor",
        "dashboard",
        Some(&req.app_id),
        "license.issued",
        "license",
        lic_id,
        serde_json::json!({ "licenseType": license_type, "maxSeats": max_seats, "mode": mode }),
    )
    .await;
    Ok(val)
}

pub async fn issue_license_in_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    req: IssueLicenseRequest,
) -> Result<serde_json::Value, AppError> {
    insert_license_with_executor(&mut **tx, &req).await
}

async fn insert_license_with_executor<'e, E: sqlx::PgExecutor<'e>>(
    executor: E,
    req: &IssueLicenseRequest,
) -> Result<serde_json::Value, AppError> {
    let lic_id = format!("lic_{}", Uuid::now_v7());
    let lease_uuid = Uuid::new_v5(&Uuid::NAMESPACE_OID, lic_id.as_bytes());
    let raw = Uuid::new_v4().simple().to_string().to_uppercase();
    let mode = if req
        .mode
        .as_deref()
        .is_some_and(|m| m.eq_ignore_ascii_case("test") || m.eq_ignore_ascii_case("sandbox"))
    {
        "test"
    } else {
        "live"
    };
    let license_key = if mode == "test" {
        format!("TT-TEST-{}-{}", &raw[0..4], &raw[4..8])
    } else {
        format!("TT-{}-{}-{}", &raw[0..4], &raw[4..8], &raw[8..12])
    };
    let license_type = req.license_type.as_deref().unwrap_or("node_locked");
    let max_seats = req.max_seats.unwrap_or(3).max(1);
    let grace_days = req.grace_period_days.unwrap_or(7).max(1);
    let expires_at = req
        .expires_in_days
        .map(|days| Utc::now() + Duration::days(days.max(1)));
    let maintenance_expires_at = req
        .maintenance_days
        .map(|days| Utc::now() + Duration::days(days.max(1)));
    let features = req
        .features
        .clone()
        .unwrap_or_else(|| serde_json::json!({ "pro": true }));

    sqlx::query(
        r#"
        INSERT INTO licenses
            (id, app_id, mode, license_key, customer_email, status, max_seats, expires_at, maintenance_expires_at, features, license_type, grace_period_days, domain_binding, lease_uuid)
        VALUES ($1, $2, $13, $3, $4, 'ACTIVE', $5, $6, $7, $8, $9, $10, $11, $12)
        "#,
    )
    .bind(&lic_id)
    .bind(req.app_id.trim())
    .bind(&license_key)
    .bind(req.customer_email.trim().to_ascii_lowercase())
    .bind(max_seats)
    .bind(expires_at)
    .bind(maintenance_expires_at)
    .bind(&features)
    .bind(license_type)
    .bind(grace_days)
    .bind(&req.domain_binding)
    .bind(lease_uuid)
    .bind(mode)
    .execute(executor)
    .await?;

    Ok(serde_json::json!({
        "id": lic_id,
        "licenseKey": license_key,
        "appId": req.app_id,
        "mode": mode,
        "customerEmail": req.customer_email,
        "licenseType": license_type,
        "maxSeats": max_seats,
        "status": "ACTIVE",
        "expiresAt": expires_at,
        "maintenanceExpiresAt": maintenance_expires_at,
    }))
}

pub async fn list_licenses_for_builder(
    db: &PgPool,
    builder_id: Uuid,
    app_id: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<serde_json::Value>, AppError> {
    let lim = limit.clamp(1, 200);
    let off = offset.max(0);
    let rows = if let Some(aid) = app_id {
        sqlx::query(
            r#"
            SELECT l.id, l.app_id, l.mode, l.license_key, l.customer_email, l.status, l.max_seats,
                   l.license_type, l.expires_at, l.maintenance_expires_at, l.domain_binding,
                   l.grace_period_days, l.imported_from, l.created_at,
                   COUNT(la.id)::BIGINT AS active_seats,
                   (SELECT COUNT(*) FROM license_leases ll WHERE ll.license_id = l.id AND ll.expires_at >= NOW())::BIGINT AS active_leases
            FROM licenses l
            JOIN projects p ON p.id = l.app_id
            LEFT JOIN license_activations la ON la.license_id = l.id
            WHERE p.builder_id = $1 AND l.app_id = $2
            GROUP BY l.id
            ORDER BY l.created_at DESC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(builder_id)
        .bind(aid)
        .bind(lim)
        .bind(off)
        .fetch_all(db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT l.id, l.app_id, l.mode, l.license_key, l.customer_email, l.status, l.max_seats,
                   l.license_type, l.expires_at, l.maintenance_expires_at, l.domain_binding,
                   l.grace_period_days, l.imported_from, l.created_at,
                   COUNT(la.id)::BIGINT AS active_seats,
                   (SELECT COUNT(*) FROM license_leases ll WHERE ll.license_id = l.id AND ll.expires_at >= NOW())::BIGINT AS active_leases
            FROM licenses l
            JOIN projects p ON p.id = l.app_id
            LEFT JOIN license_activations la ON la.license_id = l.id
            WHERE p.builder_id = $1
            GROUP BY l.id
            ORDER BY l.created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(builder_id)
        .bind(lim)
        .bind(off)
        .fetch_all(db)
        .await?
    };

    Ok(rows
        .into_iter()
        .map(|r| {
            serde_json::json!({
                "id": r.get::<String, _>("id"),
                "appId": r.get::<String, _>("app_id"),
                "mode": r.get::<String, _>("mode"),
                "licenseKey": r.get::<String, _>("license_key"),
                "customerEmail": r.get::<String, _>("customer_email"),
                "status": r.get::<String, _>("status"),
                "maxSeats": r.get::<i32, _>("max_seats"),
                "activeSeats": r.get::<i64, _>("active_seats"),
                "activeLeases": r.get::<i64, _>("active_leases"),
                "licenseType": r.get::<String, _>("license_type"),
                "expiresAt": r.get::<Option<DateTime<Utc>>, _>("expires_at"),
                "maintenanceExpiresAt": r.get::<Option<DateTime<Utc>>, _>("maintenance_expires_at"),
                "domainBinding": r.get::<Option<String>, _>("domain_binding"),
                "gracePeriodDays": r.get::<i32, _>("grace_period_days"),
                "importedFrom": r.get::<Option<String>, _>("imported_from"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at"),
            })
        })
        .collect())
}

pub async fn update_license(
    db: &PgPool,
    license_id: &str,
    req: UpdateLicenseRequest,
) -> Result<serde_json::Value, AppError> {
    let status = req
        .status
        .as_deref()
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| matches!(s.as_str(), "ACTIVE" | "REVOKED" | "EXPIRED"));
    let extend = req
        .extend_days
        .filter(|&d| d > 0)
        .map(|d| Utc::now() + Duration::days(d));

    let row = sqlx::query(
        r#"
        UPDATE licenses
        SET status = COALESCE($2, status),
            max_seats = COALESCE($3, max_seats),
            expires_at = COALESCE($4, expires_at),
            domain_binding = COALESCE($5, domain_binding),
            features = COALESCE($6, features),
            updated_at = NOW()
        WHERE id = $1
        RETURNING id, app_id, status, max_seats, expires_at
        "#,
    )
    .bind(license_id)
    .bind(status)
    .bind(req.max_seats.map(|s| s.max(1)))
    .bind(extend)
    .bind(req.domain_binding.as_deref())
    .bind(req.features)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound("license not found".into()))?;

    Ok(serde_json::json!({
        "id": row.get::<String, _>("id"),
        "appId": row.get::<String, _>("app_id"),
        "status": row.get::<String, _>("status"),
        "maxSeats": row.get::<i32, _>("max_seats"),
        "expiresAt": row.get::<Option<DateTime<Utc>>, _>("expires_at"),
    }))
}

pub async fn revoke_license(db: &PgPool, license_id: &str) -> Result<String, AppError> {
    let row = sqlx::query(
        "UPDATE licenses SET status = 'REVOKED', updated_at = NOW() WHERE id = $1 RETURNING app_id",
    )
    .bind(license_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound("license not found".into()))?;

    let app_id: String = row.get("app_id");
    let _ = record_audit_log(
        db,
        "vendor",
        "dashboard",
        Some(&app_id),
        "license.revoked",
        "license",
        license_id,
        serde_json::json!({}),
    )
    .await;
    Ok(app_id)
}

pub async fn list_license_activations(
    db: &PgPool,
    license_id: &str,
) -> Result<Vec<serde_json::Value>, AppError> {
    let rows = sqlx::query(
        r#"
        SELECT id, hwid_hash, device_name, ip_address, last_validated_at, created_at
        FROM license_activations
        WHERE license_id = $1
        ORDER BY last_validated_at DESC
        "#,
    )
    .bind(license_id)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| {
            serde_json::json!({
                "id": r.get::<String, _>("id"),
                "hwidHash": r.get::<String, _>("hwid_hash"),
                "deviceName": r.get::<Option<String>, _>("device_name"),
                "ipAddress": r.get::<Option<String>, _>("ip_address"),
                "lastValidatedAt": r.get::<DateTime<Utc>, _>("last_validated_at"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at"),
            })
        })
        .collect())
}

pub async fn delete_license_activation(
    db: &PgPool,
    license_id: &str,
    activation_id: &str,
) -> Result<(), AppError> {
    let res = sqlx::query("DELETE FROM license_activations WHERE id = $1 AND license_id = $2")
        .bind(activation_id)
        .bind(license_id)
        .execute(db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("activation not found".into()));
    }
    Ok(())
}
