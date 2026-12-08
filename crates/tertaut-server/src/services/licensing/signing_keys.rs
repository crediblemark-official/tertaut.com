use sqlx::{PgPool, Row};
use tertaut_core::{Ed25519KeyPair, LicenseType};
use uuid::Uuid;

use crate::{error::AppError, services::audit::record_audit_log};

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

    let project_exists: Option<String> =
        sqlx::query_scalar("SELECT id FROM projects WHERE id = $1")
            .bind(app_id)
            .fetch_optional(db)
            .await?;
    if project_exists.is_none() {
        return Err(AppError::NotFound(format!(
            "produk '{app_id}' tidak ditemukan"
        )));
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

    sqlx::query(
        "UPDATE product_signing_keys SET active = FALSE WHERE app_id = $1 AND active = TRUE",
    )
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

pub(crate) fn parse_license_type(raw: &str) -> LicenseType {
    match raw {
        "floating" => LicenseType::Floating,
        "perpetual_fallback" => LicenseType::PerpetualFallback,
        "domain_bound" => LicenseType::DomainBound,
        "server_bound" => LicenseType::ServerBound,
        "hardware_feature" => LicenseType::HardwareFeature,
        _ => LicenseType::NodeLocked,
    }
}
