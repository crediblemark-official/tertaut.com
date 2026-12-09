use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::error::AppError;

pub async fn build_customer_360(
    db: &sqlx::PgPool,
    app_id: &str,
    customer_row: sqlx::postgres::PgRow,
) -> Result<Value, AppError> {
    let cus_id: String = customer_row.get("id");
    let email: String = customer_row.get("email");
    let external_user_id: Option<String> = customer_row.get("external_user_id");
    let name: Option<String> = customer_row.get("name");

    let ent_rows = sqlx::query(
        r#"
        SELECT ce.id, ce.entitlement_id, e.key, e.name, ce.source_type, ce.source_id,
               ce.status, ce.expires_at, ce.grace_until
        FROM customer_entitlements ce
        JOIN entitlements e ON e.id = ce.entitlement_id
        WHERE ce.customer_id = $1
        ORDER BY ce.updated_at DESC
        "#,
    )
    .bind(&cus_id)
    .fetch_all(db)
    .await?;

    let entitlements: Vec<Value> = ent_rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "entitlementId": r.get::<String, _>("entitlement_id"),
                "key": r.get::<String, _>("key"),
                "name": r.get::<String, _>("name"),
                "sourceType": r.get::<String, _>("source_type"),
                "sourceId": r.get::<Option<String>, _>("source_id"),
                "status": r.get::<String, _>("status"),
                "expiresAt": r.get::<Option<DateTime<Utc>>, _>("expires_at"),
                "graceUntil": r.get::<Option<DateTime<Utc>>, _>("grace_until"),
            })
        })
        .collect();

    let lic_rows = sqlx::query(
        r#"
        SELECT l.id, l.license_key, l.status, l.license_type, l.max_seats, l.expires_at,
               (SELECT COUNT(*) FROM license_activations la WHERE la.license_id = l.id) AS used_seats
        FROM licenses l
        WHERE l.app_id = $1 AND (l.customer_id = $2 OR LOWER(l.customer_email) = LOWER($3))
        ORDER BY l.created_at DESC
        "#,
    )
    .bind(app_id)
    .bind(&cus_id)
    .bind(&email)
    .fetch_all(db)
    .await?;

    let licenses: Vec<Value> = lic_rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "licenseKey": r.get::<String, _>("license_key"),
                "status": r.get::<String, _>("status"),
                "licenseType": r.get::<String, _>("license_type"),
                "maxSeats": r.get::<i32, _>("max_seats"),
                "usedSeats": r.get::<i64, _>("used_seats"),
                "expiresAt": r.get::<Option<DateTime<Utc>>, _>("expires_at"),
            })
        })
        .collect();

    let wallet_balance: i64 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(balance_credits), 0)::BIGINT FROM credit_wallets WHERE app_id = $1 AND LOWER(customer_email) = LOWER($2)",
    )
    .bind(app_id)
    .bind(&email)
    .fetch_one(db)
    .await
    .unwrap_or(0);

    Ok(json!({
        "customer": {
            "id": cus_id,
            "appId": app_id,
            "email": email,
            "externalUserId": external_user_id,
            "name": name,
        },
        "entitlements": entitlements,
        "licenses": licenses,
        "creditBalance": wallet_balance,
    }))
}

pub async fn sync_entitlements_from_webhook(
    db: &sqlx::PgPool,
    app_id: &str,
    email: &str,
    license_key: Option<&str>,
    price_id: Option<&str>,
    event_id: &str,
    action: &str,
) -> Result<(), AppError> {
    let clean_email = email.trim().to_ascii_lowercase();
    if clean_email.is_empty() || !clean_email.contains('@') {
        return Ok(());
    }

    let cus_id = format!("cus_{}", &Uuid::new_v4().simple().to_string()[..12]);
    let resolved_cus_id: String = sqlx::query_scalar(
        r#"
        INSERT INTO customers (id, app_id, email)
        VALUES ($1, $2, $3)
        ON CONFLICT (app_id, LOWER(email)) DO UPDATE
        SET updated_at = NOW()
        RETURNING id
        "#,
    )
    .bind(&cus_id)
    .bind(app_id)
    .bind(&clean_email)
    .fetch_one(db)
    .await?;

    if action == "issued" {
        if let Some(key) = license_key {
            sqlx::query(
                "UPDATE licenses SET customer_id = $1, updated_at = NOW() WHERE app_id = $2 AND license_key = $3",
            )
            .bind(&resolved_cus_id)
            .bind(app_id)
            .bind(key)
            .execute(db)
            .await?;
        }

        let ent_ids: Vec<String> = if let Some(pid) = price_id.filter(|s| !s.trim().is_empty()) {
            sqlx::query_scalar(
                "SELECT entitlement_id FROM offering_entitlements WHERE app_id = $1 AND price_id = $2",
            )
            .bind(app_id)
            .bind(pid.trim())
            .fetch_all(db)
            .await?
        } else {
            Vec::new()
        };

        for ent_id in ent_ids {
            let ce_id = format!("ce_{}", &Uuid::new_v4().simple().to_string()[..12]);
            sqlx::query(
                r#"
                INSERT INTO customer_entitlements (id, app_id, customer_id, entitlement_id, source_type, source_id, status)
                VALUES ($1, $2, $3, $4, 'webhook', $5, 'ACTIVE')
                ON CONFLICT (customer_id, entitlement_id) DO UPDATE
                SET status = 'ACTIVE',
                    source_type = 'webhook',
                    source_id = EXCLUDED.source_id,
                    updated_at = NOW()
                "#,
            )
            .bind(&ce_id)
            .bind(app_id)
            .bind(&resolved_cus_id)
            .bind(&ent_id)
            .bind(event_id)
            .execute(db)
            .await?;
        }
    } else if action == "revoked" {
        sqlx::query(
            "UPDATE customer_entitlements SET status = 'REVOKED', updated_at = NOW() WHERE app_id = $1 AND customer_id = $2",
        )
        .bind(app_id)
        .bind(&resolved_cus_id)
        .execute(db)
        .await?;
    }

    Ok(())
}
