use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{error::AppError, services::audit::record_audit_log};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MigrationSource {
    LemonSqueezy,
    Polar,
    Keygen,
}

impl MigrationSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LemonSqueezy => "lemon_squeezy",
            Self::Polar => "polar",
            Self::Keygen => "keygen",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportedLicenseRecord {
    pub license_key: String,
    pub customer_email: String,
    pub status: Option<String>,
    pub max_seats: Option<i32>,
    pub expires_at: Option<DateTime<Utc>>,
    pub features: Option<Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportLicensesRequest {
    pub app_id: String,
    pub source: MigrationSource,
    pub records: Vec<ImportedLicenseRecord>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportLicensesResult {
    pub imported: usize,
    pub skipped_existing: usize,
    pub source: String,
}

/// 1-Click Migrator: preserves original license keys from Lemon Squeezy, Polar.sh, and Keygen
/// so existing end-users do not need to re-register or change keys.
pub async fn import_legacy_licenses(
    db: &PgPool,
    req: ImportLicensesRequest,
) -> Result<ImportLicensesResult, AppError> {
    let mut imported = 0usize;
    let mut skipped_existing = 0usize;

    for rec in req.records {
        let lic_id = format!("lic_{}", Uuid::now_v7());
        let status = match rec.status.as_deref().unwrap_or("ACTIVE").to_ascii_uppercase().as_str() {
            "REVOKED" | "DISABLED" => "REVOKED",
            "EXPIRED" => "EXPIRED",
            _ => "ACTIVE",
        };
        let max_seats = rec.max_seats.unwrap_or(3).max(1);
        let features = rec.features.unwrap_or_else(|| serde_json::json!({}));

        let affected = sqlx::query(
            r#"
            INSERT INTO licenses (id, app_id, mode, license_key, customer_email, status, max_seats, expires_at, features, imported_from)
            VALUES ($1, $2, 'live', $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (license_key) DO NOTHING
            "#,
        )
        .bind(&lic_id)
        .bind(&req.app_id)
        .bind(rec.license_key.trim())
        .bind(rec.customer_email.trim())
        .bind(status)
        .bind(max_seats)
        .bind(rec.expires_at)
        .bind(features)
        .bind(req.source.as_str())
        .execute(db)
        .await?
        .rows_affected();

        if affected > 0 {
            imported += 1;
        } else {
            skipped_existing += 1;
        }
    }

    let _ = record_audit_log(
        db,
        "vendor",
        "migrator",
        Some(&req.app_id),
        "licenses.migrated",
        "project",
        &req.app_id,
        serde_json::json!({
            "source": req.source.as_str(),
            "imported": imported,
            "skippedExisting": skipped_existing
        }),
    )
    .await;

    Ok(ImportLicensesResult {
        imported,
        skipped_existing,
        source: req.source.as_str().into(),
    })
}
