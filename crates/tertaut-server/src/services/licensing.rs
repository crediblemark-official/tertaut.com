use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use tertaut_core::{
    AirGapChallenge, AirGapResponse, Ed25519KeyPair, LeaseFormat, LicenseLeasePayload,
    LicenseType, SignedLicenseLease, UsageMeterBatch, sign_lease,
};
use uuid::Uuid;

use crate::{
    error::AppError,
    services::{
        audit::record_audit_log,
        tier_guard::{PlanTier, check_activation_quota},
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
    pub license_id: String,
    pub public_key_b64: String,
    pub signed_lease: SignedLicenseLease,
}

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
    pub expires_at: chrono::DateTime<Utc>,
}

pub async fn ensure_product_signing_key(
    db: &PgPool,
    app_id: &str,
) -> Result<(Ed25519KeyPair, String), AppError> {
    if let Some(row) = sqlx::query(
        r#"
        SELECT public_key_b64, private_key_pkcs8_pem
        FROM product_signing_keys
        WHERE app_id = $1 AND active = TRUE
        ORDER BY key_version DESC
        LIMIT 1
        "#,
    )
    .bind(app_id)
    .fetch_optional(db)
    .await?
    {
        let pub_b64: String = row.get("public_key_b64");
        let pem: String = row.get("private_key_pkcs8_pem");
        let kp = Ed25519KeyPair::from_pkcs8_pem(&pem)?;
        return Ok((kp, pub_b64));
    }

    let kp = Ed25519KeyPair::generate();
    let pub_b64 = kp.public_key_b64();
    let pem = kp.to_pkcs8_pem()?;
    let id = format!("psk_{}", Uuid::now_v7());

    sqlx::query(
        r#"
        INSERT INTO product_signing_keys (id, app_id, key_version, public_key_b64, private_key_pkcs8_pem, active)
        VALUES ($1, $2, 1, $3, $4, TRUE)
        ON CONFLICT (app_id, key_version) DO NOTHING
        "#,
    )
    .bind(&id)
    .bind(app_id)
    .bind(&pub_b64)
    .bind(&pem)
    .execute(db)
    .await?;

    Ok((kp, pub_b64))
}

fn parse_license_type(raw: &str) -> LicenseType {
    match raw {
        "floating" => LicenseType::Floating,
        "perpetual_fallback" => LicenseType::PerpetualFallback,
        "domain_bound" => LicenseType::DomainBound,
        "server_bound" => LicenseType::ServerBound,
        "hardware_feature" => LicenseType::HardwareFeature,
        _ => LicenseType::NodeLocked,
    }
}

pub async fn activate_license(
    db: &PgPool,
    req: ActivateRequest,
    ip_address: Option<String>,
) -> Result<ActivateResponse, AppError> {
    let row = sqlx::query(
        r#"
        SELECT id, app_id, status, max_seats, features, expires_at,
               license_type, maintenance_expires_at, grace_period_days, domain_binding
        FROM licenses
        WHERE license_key = $1
        LIMIT 1
        "#,
    )
    .bind(req.license_key.trim())
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound("license key not found".into()))?;

    let license_id: String = row.get("id");
    let app_id: String = row.get("app_id");
    let status: String = row.get("status");
    if status != "ACTIVE" {
        return Err(AppError::Forbidden(format!("license status is {status}")));
    }

    let expires_at: Option<chrono::DateTime<Utc>> = row.get("expires_at");
    let license_type_str: String = row.get("license_type");
    let license_type = parse_license_type(&license_type_str);

    if license_type != LicenseType::PerpetualFallback {
        if let Some(exp) = expires_at {
            if Utc::now() > exp {
                return Err(AppError::Forbidden("license has expired".into()));
            }
        }
    }

    let domain_binding: Option<String> = row.get("domain_binding");
    if let Some(expected_domain) = &domain_binding {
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
        .fetch_optional(db)
        .await?;

        if already_bound.is_none() {
            check_activation_quota(db, &app_id, PlanTier::Enterprise).await?;
            let max_seats: i32 = row.get("max_seats");
            let current_seats: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM license_activations WHERE license_id = $1",
            )
            .bind(&license_id)
            .fetch_one(db)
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
            .execute(db)
            .await?;
        } else {
            sqlx::query(
                "UPDATE license_activations SET last_validated_at = NOW(), ip_address = COALESCE($3, ip_address) WHERE license_id = $1 AND hwid_hash = $2",
            )
            .bind(&license_id)
            .bind(hwid)
            .bind(&ip_address)
            .execute(db)
            .await?;
        }
    }

    let (kp, public_key_b64) = ensure_product_signing_key(db, &app_id).await?;
    let features_val: serde_json::Value = row.get("features");
    let features = features_val
        .as_object()
        .map(|m| {
            m.iter()
                .filter_map(|(k, v)| if v.as_bool() == Some(true) { Some(k.clone()) } else { None })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let now = Utc::now();
    let grace_days: i32 = row.get("grace_period_days");
    let maintenance_expires_at: Option<chrono::DateTime<Utc>> = row.get("maintenance_expires_at");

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
        expires_at,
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
        "client_sdk",
        req.hwid_hash.as_deref().unwrap_or("anonymous"),
        Some(&app_id),
        "license.activate",
        "license",
        &license_id,
        serde_json::json!({ "ip": ip_address }),
    )
    .await;

    Ok(ActivateResponse {
        valid: true,
        license_id,
        public_key_b64,
        signed_lease,
    })
}

pub async fn floating_heartbeat(
    db: &PgPool,
    req: FloatingHeartbeatRequest,
    ip_address: Option<String>,
) -> Result<FloatingLeaseResponse, AppError> {
    let row = sqlx::query(
        "SELECT id, app_id, status, max_seats FROM licenses WHERE license_key = $1 LIMIT 1",
    )
    .bind(req.license_key.trim())
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound("license key not found".into()))?;

    let status: String = row.get("status");
    if status != "ACTIVE" {
        return Err(AppError::Forbidden("license is not active".into()));
    }

    let license_id: String = row.get("id");
    let max_seats: i32 = row.get("max_seats");
    let ttl = req.ttl_seconds.unwrap_or(300).clamp(30, 86_400);
    let expires_at = Utc::now() + Duration::seconds(ttl);

    // Purge expired leases first
    sqlx::query("DELETE FROM license_leases WHERE license_id = $1 AND expires_at < NOW()")
        .bind(&license_id)
        .execute(db)
        .await?;

    if let Some(existing) = sqlx::query(
        "SELECT id, lease_key FROM license_leases WHERE license_id = $1 AND hwid_hash = $2 LIMIT 1",
    )
    .bind(&license_id)
    .bind(&req.hwid_hash)
    .fetch_optional(db)
    .await?
    {
        let lease_id: String = existing.get("id");
        let existing_key: String = existing.get("lease_key");
        if let Some(provided) = &req.lease_key {
            if provided != &existing_key {
                return Err(AppError::Forbidden("invalid floating lease_key".into()));
            }
        }
        sqlx::query(
            "UPDATE license_leases SET last_heartbeat_at = NOW(), expires_at = $2, ip_address = COALESCE($3, ip_address) WHERE id = $1",
        )
        .bind(&lease_id)
        .bind(expires_at)
        .bind(&ip_address)
        .execute(db)
        .await?;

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
            .fetch_one(db)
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
    .execute(db)
    .await?;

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

pub async fn floating_release(
    db: &PgPool,
    req: FloatingReleaseRequest,
) -> Result<bool, AppError> {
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

pub async fn airgap_exchange(db: &PgPool, challenge_token: &str) -> Result<String, AppError> {
    let challenge = AirGapChallenge::decode_token(challenge_token)?;
    let activated = activate_license(
        db,
        ActivateRequest {
            license_key: challenge.license_key,
            hwid_hash: Some(challenge.hwid),
            domain: None,
            device_name: Some("airgap-device".into()),
            format: Some(LeaseFormat::MessagePack),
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

pub async fn sync_metering_batch(db: &PgPool, batch: UsageMeterBatch) -> Result<usize, AppError> {
    let mut inserted = 0usize;
    for ev in batch.events {
        let id = format!("mtr_{}", Uuid::now_v7());
        let license_row = sqlx::query("SELECT id, app_id FROM licenses WHERE id = $1 LIMIT 1")
            .bind(ev.license_id.to_string())
            .fetch_optional(db)
            .await?;

        let (lic_id, app_id) = match license_row {
            Some(r) => (r.get::<String, _>("id"), r.get::<String, _>("app_id")),
            None => (ev.license_id.to_string(), "unknown".to_string()),
        };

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

        inserted += res.rows_affected() as usize;
    }
    Ok(inserted)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductRequest {
    pub builder_id: Option<Uuid>,
    pub name: String,
    pub slug: String,
    pub app_type: Option<String>,
    pub plan_tier: Option<String>,
}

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
    pub features: Option<serde_json::Value>,
}

pub async fn create_product(
    db: &PgPool,
    req: CreateProductRequest,
) -> Result<serde_json::Value, AppError> {
    let builder_id = req.builder_id.unwrap_or_else(Uuid::nil);
    let tier = PlanTier::from_str_or_default(req.plan_tier.as_deref());
    crate::services::tier_guard::check_product_quota(db, builder_id, tier).await?;

    let app_id = format!("app_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let api_key = format!("tt_live_{}", Uuid::new_v4().simple());
    let app_type = req.app_type.as_deref().unwrap_or("desktop_onprem");

    sqlx::query(
        r#"
        INSERT INTO builders (id, api_key, email, name)
        VALUES ($1, $2, $3, 'Vendor')
        ON CONFLICT (id) DO NOTHING
        "#,
    )
    .bind(builder_id)
    .bind(format!("bld_{}", Uuid::new_v4().simple()))
    .bind(format!("{}@tertaut.local", builder_id))
    .execute(db)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO projects (id, api_key, builder_id, name, slug, mode, app_type)
        VALUES ($1, $2, $3, $4, $5, 'live', $6)
        "#,
    )
    .bind(&app_id)
    .bind(&api_key)
    .bind(builder_id)
    .bind(req.name.trim())
    .bind(req.slug.trim().to_ascii_lowercase())
    .bind(app_type)
    .execute(db)
    .await?;

    let (_, public_key_b64) = ensure_product_signing_key(db, &app_id).await?;
    let _ = record_audit_log(
        db,
        "vendor",
        &builder_id.to_string(),
        Some(&app_id),
        "product.created",
        "project",
        &app_id,
        serde_json::json!({ "name": req.name, "slug": req.slug }),
    )
    .await;

    Ok(serde_json::json!({
        "id": app_id,
        "name": req.name,
        "slug": req.slug,
        "apiKey": api_key,
        "publicKeyB64": public_key_b64,
    }))
}

pub async fn list_products(db: &PgPool) -> Result<Vec<serde_json::Value>, AppError> {
    let rows = sqlx::query(
        "SELECT id, name, slug, mode, app_type, created_at FROM projects ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| {
            serde_json::json!({
                "id": r.get::<String, _>("id"),
                "name": r.get::<String, _>("name"),
                "slug": r.get::<String, _>("slug"),
                "mode": r.get::<String, _>("mode"),
                "appType": r.get::<String, _>("app_type"),
                "createdAt": r.get::<chrono::DateTime<Utc>, _>("created_at"),
            })
        })
        .collect())
}

pub async fn issue_license(
    db: &PgPool,
    req: IssueLicenseRequest,
) -> Result<serde_json::Value, AppError> {
    let lic_id = format!("lic_{}", Uuid::now_v7());
    let raw = Uuid::new_v4().simple().to_string().to_uppercase();
    let license_key = format!("TT-{}-{}-{}", &raw[0..4], &raw[4..8], &raw[8..12]);
    let license_type = req.license_type.as_deref().unwrap_or("node_locked");
    let max_seats = req.max_seats.unwrap_or(3).max(1);
    let grace_days = req.grace_period_days.unwrap_or(7).max(1);
    let expires_at = req
        .expires_in_days
        .map(|days| Utc::now() + Duration::days(days.max(1)));
    let features = req.features.unwrap_or_else(|| serde_json::json!({ "pro": true }));

    sqlx::query(
        r#"
        INSERT INTO licenses
            (id, app_id, mode, license_key, customer_email, status, max_seats, expires_at, features, license_type, grace_period_days, domain_binding)
        VALUES ($1, $2, 'live', $3, $4, 'ACTIVE', $5, $6, $7, $8, $9, $10)
        "#,
    )
    .bind(&lic_id)
    .bind(req.app_id.trim())
    .bind(&license_key)
    .bind(req.customer_email.trim().to_ascii_lowercase())
    .bind(max_seats)
    .bind(expires_at)
    .bind(&features)
    .bind(license_type)
    .bind(grace_days)
    .bind(&req.domain_binding)
    .execute(db)
    .await?;

    let _ = record_audit_log(
        db,
        "vendor",
        "dashboard",
        Some(&req.app_id),
        "license.issued",
        "license",
        &lic_id,
        serde_json::json!({ "licenseType": license_type, "maxSeats": max_seats }),
    )
    .await;

    Ok(serde_json::json!({
        "id": lic_id,
        "licenseKey": license_key,
        "appId": req.app_id,
        "customerEmail": req.customer_email,
        "licenseType": license_type,
        "maxSeats": max_seats,
        "status": "ACTIVE",
        "expiresAt": expires_at,
    }))
}

pub async fn list_licenses(
    db: &PgPool,
    app_id: Option<&str>,
) -> Result<Vec<serde_json::Value>, AppError> {
    let rows = if let Some(aid) = app_id {
        sqlx::query(
            "SELECT id, app_id, license_key, customer_email, status, max_seats, license_type, expires_at, imported_from, created_at FROM licenses WHERE app_id = $1 ORDER BY created_at DESC LIMIT 100",
        )
        .bind(aid)
        .fetch_all(db)
        .await?
    } else {
        sqlx::query(
            "SELECT id, app_id, license_key, customer_email, status, max_seats, license_type, expires_at, imported_from, created_at FROM licenses ORDER BY created_at DESC LIMIT 100",
        )
        .fetch_all(db)
        .await?
    };

    Ok(rows
        .into_iter()
        .map(|r| {
            serde_json::json!({
                "id": r.get::<String, _>("id"),
                "appId": r.get::<String, _>("app_id"),
                "licenseKey": r.get::<String, _>("license_key"),
                "customerEmail": r.get::<String, _>("customer_email"),
                "status": r.get::<String, _>("status"),
                "maxSeats": r.get::<i32, _>("max_seats"),
                "licenseType": r.get::<String, _>("license_type"),
                "expiresAt": r.get::<Option<chrono::DateTime<Utc>>, _>("expires_at"),
                "importedFrom": r.get::<Option<String>, _>("imported_from"),
                "createdAt": r.get::<chrono::DateTime<Utc>, _>("created_at"),
            })
        })
        .collect())
}

pub async fn revoke_license(db: &PgPool, license_id: &str) -> Result<(), AppError> {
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
    Ok(())
}
