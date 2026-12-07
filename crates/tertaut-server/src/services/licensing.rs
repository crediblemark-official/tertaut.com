use chrono::{DateTime, Duration, Utc};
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
        tier_guard::{check_activation_quota, check_product_quota, resolve_app_owner_tier, resolve_vendor_tier},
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

    let project_exists: Option<String> = sqlx::query_scalar("SELECT id FROM projects WHERE id = $1")
        .bind(app_id)
        .fetch_optional(db)
        .await?;
    if project_exists.is_none() {
        return Err(AppError::NotFound(format!("produk '{app_id}' tidak ditemukan")));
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

    // Re-fetch so concurrent callers never receive an unpersisted ephemeral keypair.
    let row = sqlx::query(
        r#"
        SELECT public_key_b64, private_key_pkcs8_pem
        FROM product_signing_keys
        WHERE app_id = $1 AND active = TRUE
        ORDER BY key_version DESC
        LIMIT 1
        "#,
    )
    .bind(app_id)
    .fetch_one(db)
    .await?;

    let persisted_pub: String = row.get("public_key_b64");
    let persisted_pem: String = row.get("private_key_pkcs8_pem");
    let persisted_kp = Ed25519KeyPair::from_pkcs8_pem(&persisted_pem)?;
    Ok((persisted_kp, persisted_pub))
}

pub async fn rotate_product_signing_key(
    db: &PgPool,
    app_id: &str,
) -> Result<(i32, String), AppError> {
    let mut tx = db.begin().await?;

    let current_version: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(key_version), 0) FROM product_signing_keys WHERE app_id = $1",
    )
    .bind(app_id)
    .fetch_one(&mut *tx)
    .await?;
    let next_version = current_version + 1;

    sqlx::query("UPDATE product_signing_keys SET active = FALSE WHERE app_id = $1 AND active = TRUE")
        .bind(app_id)
        .execute(&mut *tx)
        .await?;

    let kp = Ed25519KeyPair::generate();
    let pub_b64 = kp.public_key_b64();
    let pem = kp.to_pkcs8_pem()?;
    let id = format!("psk_{}", Uuid::now_v7());

    sqlx::query(
        r#"
        INSERT INTO product_signing_keys (id, app_id, key_version, public_key_b64, private_key_pkcs8_pem, active)
        VALUES ($1, $2, $3, $4, $5, TRUE)
        "#,
    )
    .bind(&id)
    .bind(app_id)
    .bind(next_version)
    .bind(&pub_b64)
    .bind(&pem)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    let _ = record_audit_log(
        db,
        "vendor",
        "dashboard",
        Some(app_id),
        "signing_key.rotated",
        "product_signing_keys",
        &id,
        serde_json::json!({ "keyVersion": next_version }),
    )
    .await;

    Ok((next_version, pub_b64))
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
    let status: String = row.get("status");
    if status != "ACTIVE" {
        return Err(AppError::Forbidden(format!("license status is {status}")));
    }

    let expires_at: Option<DateTime<Utc>> = row.get("expires_at");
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
        if !expected_domain.trim().is_empty() {
            match &req.domain {
                Some(d) if d.eq_ignore_ascii_case(expected_domain) => {}
                _ => return Err(AppError::Forbidden("domain binding mismatch".into())),
            }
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
                .filter_map(|(k, v)| if v.as_bool() == Some(true) { Some(k.clone()) } else { None })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let now = Utc::now();
    let grace_days: i32 = row.get("grace_period_days");
    let maintenance_expires_at: Option<DateTime<Utc>> = row.get("maintenance_expires_at");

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
        app_id,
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
    let mut tx = db.begin().await?;

    let row = sqlx::query(
        "SELECT id, app_id, status, max_seats, expires_at FROM licenses WHERE license_key = $1 LIMIT 1 FOR UPDATE",
    )
    .bind(req.license_key.trim())
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("license key not found".into()))?;

    let status: String = row.get("status");
    if status != "ACTIVE" {
        return Err(AppError::Forbidden("license is not active".into()));
    }
    if let Some(exp) = row.get::<Option<DateTime<Utc>>, _>("expires_at") {
        if Utc::now() > exp {
            return Err(AppError::Forbidden("license has expired".into()));
        }
    }

    let license_id: String = row.get("id");
    let max_seats: i32 = row.get("max_seats");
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

    let now = Utc::now();
    if challenge.created_at < now - Duration::hours(24)
        || challenge.created_at > now + Duration::minutes(5)
    {
        return Err(AppError::Forbidden("airgap challenge token expired or invalid timestamp".into()));
    }

    let app_id: String = sqlx::query_scalar("SELECT app_id FROM licenses WHERE license_key = $1 LIMIT 1")
        .bind(challenge.license_key.trim())
        .fetch_optional(db)
        .await?
        .ok_or_else(|| AppError::NotFound("license key not found".into()))?;

    let expected_product_id = Uuid::new_v5(&Uuid::NAMESPACE_OID, app_id.as_bytes());
    if challenge.product_id != expected_product_id {
        return Err(AppError::Forbidden("airgap challenge product_id mismatch".into()));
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
        return Err(AppError::Conflict("airgap challenge token already redeemed".into()));
    }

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
                "SELECT id, app_id, status FROM licenses WHERE license_key = $1 LIMIT 1",
            )
            .bind(key.trim())
            .fetch_optional(db)
            .await?
        } else {
            sqlx::query(
                "SELECT id, app_id, status FROM licenses WHERE id = $1 OR id = $2 OR lease_uuid = $3 LIMIT 1",
            )
            .bind(&uuid_str)
            .bind(&prefixed)
            .bind(ev.license_id)
            .fetch_optional(db)
            .await?
        };

        let Some(r) = license_row else {
            return Err(AppError::Unauthorized("unknown licenseId in metering batch".into()));
        };
        let status: String = r.get("status");
        if status != "ACTIVE" {
            return Err(AppError::Forbidden("cannot sync metering for inactive license".into()));
        }

        let lic_id: String = r.get("id");
        let app_id: String = r.get("app_id");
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

        inserted += res.rows_affected() as usize;
    }
    Ok(inserted)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProductRequest {
    pub builder_id: Option<Uuid>,
    pub user_id: Option<String>,
    pub builder_email: Option<String>,
    pub builder_name: Option<String>,
    pub name: String,
    pub slug: String,
    pub app_type: Option<String>,
    pub price_cents: Option<i64>,
    pub currency: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProductRequest {
    pub name: Option<String>,
    pub app_type: Option<String>,
    pub price_cents: Option<i64>,
    pub currency: Option<String>,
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
    pub maintenance_days: Option<i64>,
    pub features: Option<serde_json::Value>,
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

pub async fn create_product(
    db: &PgPool,
    req: CreateProductRequest,
) -> Result<serde_json::Value, AppError> {
    let builder_id = req
        .builder_id
        .ok_or_else(|| AppError::Unauthorized("builder_id required".into()))?;
    let tier = resolve_vendor_tier(db, builder_id).await?;
    check_product_quota(db, builder_id, tier).await?;

    let app_id = format!("app_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let api_key = format!("tt_live_{}", Uuid::new_v4().simple());
    let app_type = req.app_type.as_deref().unwrap_or("desktop_onprem");
    let price_cents = req.price_cents.unwrap_or(299_000).max(0);
    let currency = req
        .currency
        .as_deref()
        .unwrap_or("IDR")
        .trim()
        .to_ascii_uppercase();
    let email = req
        .builder_email
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("{builder_id}@tertaut.local"));
    let bname = req
        .builder_name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Vendor");

    let builder_exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM builders WHERE id = $1 LIMIT 1")
            .bind(builder_id)
            .fetch_optional(db)
            .await?;

    if builder_exists.is_none() {
        let email_taken: Option<Uuid> =
            sqlx::query_scalar("SELECT id FROM builders WHERE LOWER(email) = LOWER($1) LIMIT 1")
                .bind(&email)
                .fetch_optional(db)
                .await?;
        let safe_email = if email_taken.is_some() {
            format!("{builder_id}@tertaut.local")
        } else {
            email
        };

        sqlx::query(
            r#"
            INSERT INTO builders (id, user_id, api_key, email, name)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (id) DO NOTHING
            "#,
        )
        .bind(builder_id)
        .bind(req.user_id.as_deref())
        .bind(format!("bld_{}", Uuid::new_v4().simple()))
        .bind(&safe_email)
        .bind(bname)
        .execute(db)
        .await?;
    }

    sqlx::query(
        r#"
        INSERT INTO projects (id, api_key, builder_id, name, slug, mode, app_type, price_cents, currency)
        VALUES ($1, $2, $3, $4, $5, 'live', $6, $7, $8)
        "#,
    )
    .bind(&app_id)
    .bind(&api_key)
    .bind(builder_id)
    .bind(req.name.trim())
    .bind(req.slug.trim().to_ascii_lowercase())
    .bind(app_type)
    .bind(price_cents)
    .bind(&currency)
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
        "appType": app_type,
        "priceCents": price_cents,
        "currency": currency,
        "apiKey": api_key,
        "publicKeyB64": public_key_b64,
    }))
}

pub fn mask_api_key(key: &str) -> String {
    let trimmed = key.trim();
    if trimmed.len() >= 12 {
        format!("{}••••{}", &trimmed[..8.min(trimmed.len())], &trimmed[trimmed.len() - 4..])
    } else if !trimmed.is_empty() {
        "tt_live_••••".to_string()
    } else {
        String::new()
    }
}

pub async fn list_products_for_builder(
    db: &PgPool,
    builder_id: Uuid,
) -> Result<Vec<serde_json::Value>, AppError> {
    let rows = sqlx::query(
        "SELECT id, name, slug, mode, app_type, price_cents, currency, api_key, created_at FROM projects WHERE builder_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(builder_id)
    .fetch_all(db)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| {
            let api_key = r.get::<String, _>("api_key");
            serde_json::json!({
                "id": r.get::<String, _>("id"),
                "name": r.get::<String, _>("name"),
                "slug": r.get::<String, _>("slug"),
                "mode": r.get::<String, _>("mode"),
                "appType": r.get::<String, _>("app_type"),
                "priceCents": r.get::<i64, _>("price_cents"),
                "currency": r.get::<String, _>("currency"),
                "apiKeyPreview": mask_api_key(&api_key),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at"),
            })
        })
        .collect())
}

pub async fn rotate_product_api_key(
    db: &PgPool,
    builder_id: Uuid,
    app_id: &str,
) -> Result<(String, String), AppError> {
    let new_key = format!("tt_live_{}", Uuid::new_v4().simple());
    let row = sqlx::query(
        "UPDATE projects SET api_key = $2, updated_at = NOW() WHERE id = $1 RETURNING id",
    )
    .bind(app_id)
    .bind(&new_key)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound("product not found".into()))?;

    let _id: String = row.get("id");
    let preview = mask_api_key(&new_key);
    let _ = record_audit_log(
        db,
        "vendor",
        &builder_id.to_string(),
        Some(app_id),
        "api_key.rotated",
        "project",
        app_id,
        serde_json::json!({ "preview": preview }),
    )
    .await;

    Ok((new_key, preview))
}

pub async fn update_product(
    db: &PgPool,
    app_id: &str,
    req: UpdateProductRequest,
) -> Result<serde_json::Value, AppError> {
    let row = sqlx::query(
        r#"
        UPDATE projects
        SET name = COALESCE($2, name),
            app_type = COALESCE($3, app_type),
            price_cents = COALESCE($4, price_cents),
            currency = COALESCE($5, currency),
            updated_at = NOW()
        WHERE id = $1
        RETURNING id, name, slug, mode, app_type, price_cents, currency
        "#,
    )
    .bind(app_id)
    .bind(req.name.as_deref().map(str::trim))
    .bind(req.app_type.as_deref())
    .bind(req.price_cents.map(|c| c.max(0)))
    .bind(req.currency.as_deref().map(|c| c.trim().to_ascii_uppercase()))
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound("product not found".into()))?;

    Ok(serde_json::json!({
        "id": row.get::<String, _>("id"),
        "name": row.get::<String, _>("name"),
        "slug": row.get::<String, _>("slug"),
        "mode": row.get::<String, _>("mode"),
        "appType": row.get::<String, _>("app_type"),
        "priceCents": row.get::<i64, _>("price_cents"),
        "currency": row.get::<String, _>("currency"),
    }))
}

pub async fn delete_product(db: &PgPool, app_id: &str) -> Result<(), AppError> {
    let res = sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(app_id)
        .execute(db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("product not found".into()));
    }
    Ok(())
}

pub async fn issue_license(
    db: &PgPool,
    req: IssueLicenseRequest,
) -> Result<serde_json::Value, AppError> {
    let lic_id = format!("lic_{}", Uuid::now_v7());
    let lease_uuid = Uuid::new_v5(&Uuid::NAMESPACE_OID, lic_id.as_bytes());
    let raw = Uuid::new_v4().simple().to_string().to_uppercase();
    let license_key = format!("TT-{}-{}-{}", &raw[0..4], &raw[4..8], &raw[8..12]);
    let license_type = req.license_type.as_deref().unwrap_or("node_locked");
    let max_seats = req.max_seats.unwrap_or(3).max(1);
    let grace_days = req.grace_period_days.unwrap_or(7).max(1);
    let expires_at = req
        .expires_in_days
        .map(|days| Utc::now() + Duration::days(days.max(1)));
    let maintenance_expires_at = req
        .maintenance_days
        .map(|days| Utc::now() + Duration::days(days.max(1)));
    let features = req.features.unwrap_or_else(|| serde_json::json!({ "pro": true }));

    sqlx::query(
        r#"
        INSERT INTO licenses
            (id, app_id, mode, license_key, customer_email, status, max_seats, expires_at, maintenance_expires_at, features, license_type, grace_period_days, domain_binding, lease_uuid)
        VALUES ($1, $2, 'live', $3, $4, 'ACTIVE', $5, $6, $7, $8, $9, $10, $11, $12)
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
            SELECT l.id, l.app_id, l.license_key, l.customer_email, l.status, l.max_seats,
                   l.license_type, l.expires_at, l.maintenance_expires_at, l.domain_binding,
                   l.grace_period_days, l.imported_from, l.created_at,
                   COUNT(la.id)::BIGINT AS active_seats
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
            SELECT l.id, l.app_id, l.license_key, l.customer_email, l.status, l.max_seats,
                   l.license_type, l.expires_at, l.maintenance_expires_at, l.domain_binding,
                   l.grace_period_days, l.imported_from, l.created_at,
                   COUNT(la.id)::BIGINT AS active_seats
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
                "licenseKey": r.get::<String, _>("license_key"),
                "customerEmail": r.get::<String, _>("customer_email"),
                "status": r.get::<String, _>("status"),
                "maxSeats": r.get::<i32, _>("max_seats"),
                "activeSeats": r.get::<i64, _>("active_seats"),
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
