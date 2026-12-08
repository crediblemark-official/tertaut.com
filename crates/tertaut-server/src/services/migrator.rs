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

pub async fn import_legacy_licenses(
    db: &PgPool,
    req: ImportLicensesRequest,
) -> Result<ImportLicensesResult, AppError> {
    let mut imported = 0usize;
    let mut skipped_existing = 0usize;

    for rec in req.records {
        let trimmed_key = rec.license_key.trim();
        if trimmed_key.is_empty() {
            continue;
        }
        let lic_id = format!("lic_{}", Uuid::now_v7());
        let lease_uuid = Uuid::new_v5(&Uuid::NAMESPACE_OID, lic_id.as_bytes());
        let status = match rec
            .status
            .as_deref()
            .unwrap_or("ACTIVE")
            .to_ascii_uppercase()
            .as_str()
        {
            "REVOKED" | "DISABLED" => "REVOKED",
            "EXPIRED" => "EXPIRED",
            _ => "ACTIVE",
        };
        let max_seats = rec.max_seats.unwrap_or(3).max(1);
        let features = rec.features.unwrap_or_else(|| serde_json::json!({}));

        let affected = sqlx::query(
            r#"
            INSERT INTO licenses (id, app_id, mode, license_key, customer_email, status, max_seats, expires_at, features, imported_from, lease_uuid)
            VALUES ($1, $2, 'live', $3, $4, $5, $6, $7, $8, $9, $10)
            ON CONFLICT (license_key) DO NOTHING
            "#,
        )
        .bind(&lic_id)
        .bind(&req.app_id)
        .bind(trimmed_key)
        .bind(rec.customer_email.trim().to_ascii_lowercase())
        .bind(status)
        .bind(max_seats)
        .bind(rec.expires_at)
        .bind(features)
        .bind(req.source.as_str())
        .bind(lease_uuid)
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

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PullMigrateRequest {
    pub app_id: String,
    pub source: MigrationSource,
    pub api_token: String,
    pub account_id: Option<String>,
}

fn validate_account_id(raw: &str) -> Result<&str, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 128
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(AppError::BadRequest(
            "invalid Keygen accountId format".into(),
        ));
    }
    Ok(trimmed)
}

pub async fn pull_and_import_legacy_licenses(
    db: &PgPool,
    http: &reqwest::Client,
    req: PullMigrateRequest,
) -> Result<ImportLicensesResult, AppError> {
    let mut records = Vec::new();
    let max_pages = 500usize;

    for page in 1..=max_pages {
        let url = match req.source {
            MigrationSource::LemonSqueezy => {
                format!(
                    "https://api.lemonsqueezy.com/v1/license-keys?page[size]=100&page[number]={page}"
                )
            }
            MigrationSource::Polar => {
                format!("https://api.polar.sh/v1/license-keys?limit=100&page={page}")
            }
            MigrationSource::Keygen => {
                let acc = req.account_id.as_deref().ok_or_else(|| {
                    AppError::BadRequest("account_id is required for Keygen pull".into())
                })?;
                let safe_acc = validate_account_id(acc)?;
                format!(
                    "https://api.keygen.sh/v1/accounts/{safe_acc}/licenses?page[size]=100&page[number]={page}"
                )
            }
        };

        let resp = http
            .get(&url)
            .bearer_auth(req.api_token.trim())
            .header("accept", "application/json")
            .send()
            .await
            .map_err(|e| {
                AppError::Internal(anyhow::anyhow!("migrator upstream request failed: {e}"))
            })?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(AppError::BadRequest(format!(
                "upstream migrator API returned {status}: {text}"
            )));
        }

        let body: Value = resp.json().await.map_err(|e| {
            AppError::Internal(anyhow::anyhow!("invalid JSON from upstream migrator: {e}"))
        })?;

        let items = body
            .get("data")
            .or_else(|| body.get("items"))
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        if items.is_empty() {
            break;
        }

        let page_len = items.len();
        for item in items {
            let attrs = item.get("attributes").unwrap_or(&item);
            let key = attrs
                .get("key")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if key.is_empty() {
                continue;
            }
            let email = attrs
                .get("user_email")
                .or_else(|| attrs.get("customer_email"))
                .or_else(|| attrs.get("email"))
                .or_else(|| attrs.pointer("/owner/email"))
                .or_else(|| attrs.pointer("/customer/email"))
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty() && s.contains('@'));
            let Some(email) = email else {
                tracing::warn!(
                    source = req.source.as_str(),
                    license_key = %key,
                    "skipping migrated license without valid customer email"
                );
                continue;
            };
            let status = attrs
                .get("status")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let max_seats = attrs
                .get("activation_limit")
                .or_else(|| attrs.get("limit_activations"))
                .or_else(|| attrs.get("maxMachines"))
                .and_then(|v| v.as_i64())
                .map(|n| n as i32);
            let expires_at = attrs
                .get("expires_at")
                .or_else(|| attrs.get("expiry"))
                .and_then(|v| v.as_str())
                .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.with_timezone(&Utc));
            let features = attrs.get("metadata").cloned();

            records.push(ImportedLicenseRecord {
                license_key: key,
                customer_email: email,
                status,
                max_seats,
                expires_at,
                features,
            });
        }

        if page_len < 100 {
            break;
        }
    }

    import_legacy_licenses(
        db,
        ImportLicensesRequest {
            app_id: req.app_id,
            source: req.source,
            records,
        },
    )
    .await
}
