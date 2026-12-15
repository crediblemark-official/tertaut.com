use serde_json::Value;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::AppError;

const AUDIT_CHAIN_LOCK_ID: i64 = 73910421;

pub fn compute_entry_hash(
    prev_hash: &str,
    actor_type: &str,
    actor_id: &str,
    action: &str,
    resource_id: &str,
    metadata: &Value,
) -> String {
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
    hasher.finalize().to_hex().to_string()
}

pub async fn record_audit_log(
    db: &PgPool,
    actor: (&str, &str),
    app_id: Option<&str>,
    action: &str,
    resource_type: &str,
    resource_id: &str,
    metadata: Value,
) -> Result<(), AppError> {
    let (actor_type, actor_id) = actor;
    let mut tx = db.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(AUDIT_CHAIN_LOCK_ID)
        .execute(&mut *tx)
        .await?;

    let prev_hash: String = sqlx::query_scalar(
        "SELECT entry_hash FROM immutable_audit_logs ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .fetch_optional(&mut *tx)
    .await?
    .unwrap_or_else(|| "GENESIS".to_string());

    let id = format!("aud_{}", Uuid::now_v7());
    let entry_hash = compute_entry_hash(
        &prev_hash,
        actor_type,
        actor_id,
        action,
        resource_id,
        &metadata,
    );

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
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

pub async fn list_audit_logs_for_builder(
    db: &PgPool,
    builder_id: Uuid,
    app_id: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<Value>, AppError> {
    let rows = if let Some(aid) = app_id {
        sqlx::query(
            r#"
            SELECT al.id, al.actor_type, al.actor_id, al.app_id, al.action, al.resource_type, al.resource_id, al.metadata, al.prev_hash, al.entry_hash, al.created_at
            FROM immutable_audit_logs al
            JOIN projects p ON p.id = al.app_id
            WHERE p.builder_id = $1 AND al.app_id = $2
            ORDER BY al.created_at DESC, al.id DESC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(builder_id)
        .bind(aid)
        .bind(limit.clamp(1, 200))
        .bind(offset.max(0))
        .fetch_all(db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT al.id, al.actor_type, al.actor_id, al.app_id, al.action, al.resource_type, al.resource_id, al.metadata, al.prev_hash, al.entry_hash, al.created_at
            FROM immutable_audit_logs al
            JOIN projects p ON p.id = al.app_id
            WHERE p.builder_id = $1
            ORDER BY al.created_at DESC, al.id DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(builder_id)
        .bind(limit.clamp(1, 200))
        .bind(offset.max(0))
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

pub async fn verify_audit_chain(db: &PgPool) -> Result<Value, AppError> {
    let mut expected_prev = "GENESIS".to_string();
    let mut broken_at: Option<String> = None;
    let mut total: usize = 0;
    let mut offset: i64 = 0;
    const BATCH_SIZE: i64 = 5000;

    loop {
        let rows = sqlx::query(
            r#"
            SELECT id, actor_type, actor_id, action, resource_id, metadata, prev_hash, entry_hash
            FROM immutable_audit_logs
            ORDER BY created_at ASC, id ASC
            LIMIT $1 OFFSET $2
            "#,
        )
        .bind(BATCH_SIZE)
        .bind(offset)
        .fetch_all(db)
        .await?;

        if rows.is_empty() {
            break;
        }
        let batch_len = rows.len() as i64;
        total += rows.len();

        for r in rows {
            let id: String = r.get("id");
            let prev_hash: String = r.get("prev_hash");
            let entry_hash: String = r.get("entry_hash");
            let actor_type: String = r.get("actor_type");
            let actor_id: String = r.get("actor_id");
            let action: String = r.get("action");
            let resource_id: String = r.get("resource_id");
            let metadata: Value = r.get("metadata");

            let recomputed = compute_entry_hash(
                &prev_hash,
                &actor_type,
                &actor_id,
                &action,
                &resource_id,
                &metadata,
            );

            if prev_hash != expected_prev || recomputed != entry_hash {
                broken_at = Some(id);
                break;
            }
            expected_prev = entry_hash;
        }

        if broken_at.is_some() || batch_len < BATCH_SIZE {
            break;
        }
        offset += batch_len;
    }

    Ok(serde_json::json!({
        "valid": broken_at.is_none(),
        "checkedEntries": total,
        "brokenAtId": broken_at,
    }))
}
