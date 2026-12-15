use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use tertaut_core::{LeaseFormat, LicenseLeasePayload, LicenseType, SignedLicenseLease, sign_lease};
use uuid::Uuid;

use super::signing_keys::{ensure_product_signing_key, parse_license_type};
use crate::{
    error::AppError,
    services::{
        audit::record_audit_log,
        tier_guard::{
            check_activation_quota, check_product_and_account_active, resolve_app_owner_tier,
        },
    },
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivateRequest {
    pub license_key: String,
    pub hwid_hash: Option<String>,
    pub domain: Option<String>,
    pub device_name: Option<String>,
    pub format: Option<LeaseFormat>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivateResponse {
    pub valid: bool,
    pub app_id: String,
    pub license_id: String,
    pub public_key_b64: String,
    pub signed_lease: SignedLicenseLease,
}

pub async fn activate_license(
    db: &PgPool,
    req: ActivateRequest,
    ip_address: Option<String>,
) -> Result<ActivateResponse, AppError> {
    let mut tx = db.begin().await?;

    let row = sqlx::query(
        r#"
        SELECT id, app_id, status, max_seats, features, expires_at,
               license_type, maintenance_expires_at, grace_period_days, domain_binding
        FROM licenses
        WHERE license_key = $1
        LIMIT 1
        FOR UPDATE
        "#,
    )
    .bind(req.license_key.trim())
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("license key not found".into()))?;

    let license_id: String = row.get("id");
    let app_id: String = row.get("app_id");
    check_product_and_account_active(db, &app_id).await?;
    let status: String = row.get("status");
    if status != "ACTIVE" {
        return Err(AppError::Forbidden(format!("license status is {status}")));
    }

    let expires_at: Option<DateTime<Utc>> = row.get("expires_at");
    let maintenance_expires_at: Option<DateTime<Utc>> = row.get("maintenance_expires_at");
    let license_type_str: String = row.get("license_type");
    let mut license_type = parse_license_type(&license_type_str);

    if license_type == LicenseType::NodeLocked {
        let has_domain = req.domain.as_deref().is_some_and(|d| !d.trim().is_empty());
        let has_hwid = req
            .hwid_hash
            .as_deref()
            .is_some_and(|h| !h.trim().is_empty());
        if has_domain && !has_hwid {
            license_type = LicenseType::DomainBound;
            sqlx::query("UPDATE licenses SET license_type = 'domain_bound' WHERE id = $1")
                .bind(&license_id)
                .execute(&mut *tx)
                .await?;
        } else if maintenance_expires_at.is_some() {
            license_type = LicenseType::PerpetualFallback;
            sqlx::query("UPDATE licenses SET license_type = 'perpetual_fallback' WHERE id = $1")
                .bind(&license_id)
                .execute(&mut *tx)
                .await?;
        }
    }

    if license_type != LicenseType::PerpetualFallback
        && let Some(exp) = expires_at
        && Utc::now() > exp
    {
        return Err(AppError::Forbidden("license has expired".into()));
    }

    let domain_binding: Option<String> = row.get("domain_binding");
    if let Some(expected_domain) = &domain_binding
        && !expected_domain.trim().is_empty()
    {
        match &req.domain {
            Some(d) if d.eq_ignore_ascii_case(expected_domain) => {}
            _ => return Err(AppError::Forbidden("domain binding mismatch".into())),
        }
    }

    if let Some(hwid) = &req.hwid_hash {
        let already_bound: Option<String> = sqlx::query_scalar(
            "SELECT id FROM license_activations WHERE license_id = $1 AND hwid_hash = $2",
        )
        .bind(&license_id)
        .bind(hwid)
        .fetch_optional(&mut *tx)
        .await?;

        if already_bound.is_none() {
            let owner_tier = resolve_app_owner_tier(db, &app_id).await?;
            check_activation_quota(db, &app_id, owner_tier).await?;
            let max_seats: i32 = row.get("max_seats");
            let current_seats: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM license_activations WHERE license_id = $1",
            )
            .bind(&license_id)
            .fetch_one(&mut *tx)
            .await?;

            if current_seats >= i64::from(max_seats) {
                return Err(AppError::Forbidden(format!(
                    "seat limit reached ({current_seats}/{max_seats})"
                )));
            }

            let act_id = format!("act_{}", Uuid::now_v7());
            sqlx::query(
                r#"
                INSERT INTO license_activations (id, license_id, hwid_hash, device_name, ip_address)
                VALUES ($1, $2, $3, $4, $5)
                "#,
            )
            .bind(&act_id)
            .bind(&license_id)
            .bind(hwid)
            .bind(&req.device_name)
            .bind(&ip_address)
            .execute(&mut *tx)
            .await?;
        } else {
            sqlx::query(
                "UPDATE license_activations SET last_validated_at = NOW(), ip_address = COALESCE($3, ip_address) WHERE license_id = $1 AND hwid_hash = $2",
            )
            .bind(&license_id)
            .bind(hwid)
            .bind(&ip_address)
            .execute(&mut *tx)
            .await?;
        }
    }

    tx.commit().await?;

    let (kp, public_key_b64) = ensure_product_signing_key(db, &app_id).await?;
    let features_val: serde_json::Value = row.get("features");
    let features = features_val
        .as_object()
        .map(|m| {
            m.iter()
                .filter_map(|(k, v)| {
                    if v.as_bool() == Some(true) {
                        Some(k.clone())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let now = Utc::now();
    let grace_days: i32 = row.get("grace_period_days");

    let proj_policy =
        sqlx::query("SELECT lease_ttl_policy, lease_max_days FROM projects WHERE id = $1 LIMIT 1")
            .bind(&app_id)
            .fetch_optional(db)
            .await?;

    let (lease_ttl_policy, lease_max_days) = proj_policy
        .map(|r| {
            (
                r.get::<String, _>("lease_ttl_policy"),
                r.get::<i32, _>("lease_max_days").clamp(1, 365),
            )
        })
        .unwrap_or_else(|| ("sync_subscription".to_string(), 7));

    let lease_expires_at = compute_synced_lease_expiry(
        now,
        expires_at,
        &lease_ttl_policy,
        lease_max_days,
        grace_days,
    );

    let payload = LicenseLeasePayload {
        lease_id: Uuid::now_v7(),
        license_id: Uuid::new_v5(&Uuid::NAMESPACE_OID, license_id.as_bytes()),
        product_id: Uuid::new_v5(&Uuid::NAMESPACE_OID, app_id.as_bytes()),
        tenant_id: app_id.clone(),
        license_type,
        hwid: req.hwid_hash.clone(),
        domain: domain_binding.or(req.domain),
        features,
        entitlements: features_val,
        issued_at: now,
        expires_at: lease_expires_at,
        maintenance_expires_at,
        grace_period_days: grace_days.max(1) as u32,
        last_verified_at: now,
    };

    let signed_lease = sign_lease(
        kp.signing_key(),
        &payload,
        req.format.unwrap_or(LeaseFormat::Json),
    )?;

    let _ = record_audit_log(
        db,
        (
            "client_sdk",
            req.hwid_hash.as_deref().unwrap_or("anonymous"),
        ),
        Some(&app_id),
        "license.activate",
        "license",
        &license_id,
        serde_json::json!({ "ip": ip_address }),
    )
    .await;

    Ok(ActivateResponse {
        valid: true,
        app_id,
        license_id,
        public_key_b64,
        signed_lease,
    })
}

pub fn compute_synced_lease_expiry(
    now: DateTime<Utc>,
    expires_at: Option<DateTime<Utc>>,
    lease_ttl_policy: &str,
    lease_max_days: i32,
    grace_days: i32,
) -> Option<DateTime<Utc>> {
    if lease_ttl_policy == "sync_subscription" {
        expires_at.map(|exp| {
            let max_cap = now + chrono::Duration::days(i64::from(lease_max_days.clamp(1, 365)));
            let sub_with_grace = exp + chrono::Duration::days(i64::from(grace_days.max(0)));
            if max_cap < sub_with_grace {
                max_cap
            } else {
                sub_with_grace
            }
        })
    } else {
        expires_at
    }
}
