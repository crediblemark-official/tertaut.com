use serde_json::Value;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::AppError;

pub async fn record_audit_log(
    db: &PgPool,
    actor_type: &str,
    actor_id: &str,
    app_id: Option<&str>,
    action: &str,
    resource_type: &str,
    resource_id: &str,
    metadata: Value,
) -> Result<(), AppError> {
    let prev_hash: String = sqlx::query_scalar(
        "SELECT entry_hash FROM immutable_audit_logs ORDER BY created_at DESC LIMIT 1",
    )
    .fetch_optional(db)
    .await?
    .unwrap_or_else(|| "GENESIS".to_string());

    let id = format!("aud_{}", Uuid::now_v7());
    let mut hasher = blake3::Hasher::new();
    hasher.update(prev_hash.as_bytes());
    hasher.update(b"|");
    hasher.update(actor_type.as_bytes());
    hasher.update(b"|");
    hasher.update(actor_id.as_bytes());
    hasher.update(b"|");
    hasher.update(action.as_bytes());
    hasher.update(b"|");
    hasher.update(resource_id.as_bytes());
    hasher.update(b"|");
    hasher.update(metadata.to_string().as_bytes());
    let entry_hash = hasher.finalize().to_hex().to_string();

    sqlx::query(
        r#"
        INSERT INTO immutable_audit_logs
            (id, actor_type, actor_id, app_id, action, resource_type, resource_id, metadata, prev_hash, entry_hash)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        "#,
    )
    .bind(&id)
    .bind(actor_type)
    .bind(actor_id)
    .bind(app_id)
    .bind(action)
    .bind(resource_type)
    .bind(resource_id)
    .bind(metadata)
    .bind(&prev_hash)
    .bind(&entry_hash)
    .execute(db)
    .await?;

    Ok(())
}

pub async fn list_audit_logs(
    db: &PgPool,
    app_id: Option<&str>,
    limit: i64,
) -> Result<Vec<Value>, AppError> {
    let rows = if let Some(aid) = app_id {
        sqlx::query(
            r#"
            SELECT id, actor_type, actor_id, app_id, action, resource_type, resource_id, metadata, prev_hash, entry_hash, created_at
            FROM immutable_audit_logs
            WHERE app_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#,
        )
        .bind(aid)
        .bind(limit.clamp(1, 200))
        .fetch_all(db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT id, actor_type, actor_id, app_id, action, resource_type, resource_id, metadata, prev_hash, entry_hash, created_at
            FROM immutable_audit_logs
            ORDER BY created_at DESC
            LIMIT $1
            "#,
        )
        .bind(limit.clamp(1, 200))
        .fetch_all(db)
        .await?
    };

    Ok(rows
        .into_iter()
        .map(|r| {
            serde_json::json!({
                "id": r.get::<String, _>("id"),
                "actorType": r.get::<String, _>("actor_type"),
                "actorId": r.get::<String, _>("actor_id"),
                "appId": r.get::<Option<String>, _>("app_id"),
                "action": r.get::<String, _>("action"),
                "resourceType": r.get::<String, _>("resource_type"),
                "resourceId": r.get::<String, _>("resource_id"),
                "metadata": r.get::<Value, _>("metadata"),
                "prevHash": r.get::<String, _>("prev_hash"),
                "entryHash": r.get::<String, _>("entry_hash"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
            })
        })
        .collect())
}
