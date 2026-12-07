use std::time::Duration;

use chrono::Utc;
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::services::package_proxy::validate_safe_external_url;

type HmacSha256 = Hmac<Sha256>;

fn sign_payload(secret: &str, body: &[u8]) -> String {
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return String::new();
    };
    mac.update(body);
    hex::encode(mac.finalize().into_bytes())
}

pub fn dispatch_outbound_event(
    db: PgPool,
    http: reqwest::Client,
    app_id: String,
    event_type: String,
    payload: Value,
) {
    tokio::spawn(async move {
        if let Err(err) = deliver_matching_webhooks(&db, &http, &app_id, &event_type, &payload, None).await {
            tracing::warn!(%app_id, %event_type, error = %err, "outbound webhook dispatch failed");
        }
    });
}

pub async fn deliver_single_webhook_test(
    db: &PgPool,
    http: &reqwest::Client,
    webhook_id: Uuid,
    app_id: &str,
) -> Result<(String, Option<i32>, Option<String>), crate::error::AppError> {
    let payload = serde_json::json!({
        "event": "webhook.test",
        "appId": app_id,
        "timestamp": Utc::now().to_rfc3339(),
    });
    deliver_matching_webhooks(db, http, app_id, "webhook.test", &payload, Some(webhook_id))
        .await
        .map_err(crate::error::AppError::Internal)
}

async fn deliver_matching_webhooks(
    db: &PgPool,
    http: &reqwest::Client,
    app_id: &str,
    event_type: &str,
    payload: &Value,
    only_webhook_id: Option<Uuid>,
) -> anyhow::Result<(String, Option<i32>, Option<String>)> {
    let rows = if let Some(wid) = only_webhook_id {
        sqlx::query(
            "SELECT id, target_url, event_filter, secret FROM outbound_webhooks WHERE id = $1 AND app_id = $2",
        )
        .bind(wid)
        .bind(app_id)
        .fetch_all(db)
        .await?
    } else {
        sqlx::query(
            "SELECT id, target_url, event_filter, secret FROM outbound_webhooks WHERE app_id = $1 AND enabled = TRUE",
        )
        .bind(app_id)
        .fetch_all(db)
        .await?
    };

    let mut last_result = ("SKIPPED".to_string(), None, None);
    let body_json = serde_json::json!({
        "id": format!("evt_{}", Uuid::now_v7()),
        "event": event_type,
        "appId": app_id,
        "createdAt": Utc::now().to_rfc3339(),
        "data": payload,
    });
    let body_bytes = serde_json::to_vec(&body_json)?;

    for r in rows {
        let webhook_id: Uuid = r.get("id");
        let target_url: String = r.get("target_url");
        let filter: String = r.get("event_filter");
        let secret: Option<String> = r.get("secret");

        if only_webhook_id.is_none() && filter != "*" && !filter.split(',').any(|f| f.trim() == event_type) {
            continue;
        }

        if let Err(err) = validate_safe_external_url(&target_url).await {
            let err_str = err.to_string();
            record_delivery(db, webhook_id, app_id, event_type, &body_json, "BLOCKED", 1, None, Some(&err_str)).await;
            last_result = ("BLOCKED".into(), None, Some(err_str));
            continue;
        }

        let mut status_str = "FAILED".to_string();
        let mut resp_code: Option<i32> = None;
        let mut last_err: Option<String> = None;
        let mut attempts_used = 0i32;

        for attempt in 1..=3 {
            attempts_used = attempt;
            let mut req = http
                .post(&target_url)
                .header("content-type", "application/json")
                .header("x-tertaut-event", event_type)
                .body(body_bytes.clone());

            if let Some(sec) = secret.as_deref().filter(|s| !s.is_empty()) {
                req = req.header("x-tertaut-signature", sign_payload(sec, &body_bytes));
            }

            match req.send().await {
                Ok(resp) => {
                    let code = i32::from(resp.status().as_u16());
                    resp_code = Some(code);
                    if resp.status().is_success() {
                        status_str = "DELIVERED".to_string();
                        last_err = None;
                        break;
                    } else {
                        last_err = Some(format!("HTTP {code}"));
                    }
                }
                Err(e) => {
                    last_err = Some(e.to_string());
                }
            }

            if attempt < 3 {
                tokio::time::sleep(Duration::from_millis(250 * u64::from(attempt as u32))).await;
            }
        }

        record_delivery(
            db,
            webhook_id,
            app_id,
            event_type,
            &body_json,
            &status_str,
            attempts_used,
            resp_code,
            last_err.as_deref(),
        )
        .await;
        last_result = (status_str, resp_code, last_err);
    }

    Ok(last_result)
}

async fn record_delivery(
    db: &PgPool,
    webhook_id: Uuid,
    app_id: &str,
    event_type: &str,
    payload: &Value,
    status: &str,
    attempts: i32,
    response_code: Option<i32>,
    last_error: Option<&str>,
) {
    let delivered_at = if status == "DELIVERED" {
        Some(Utc::now())
    } else {
        None
    };
    let _ = sqlx::query(
        r#"
        INSERT INTO outbound_webhook_deliveries
            (id, webhook_id, app_id, event_type, payload, status, attempts, response_code, last_error, delivered_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(webhook_id)
    .bind(app_id)
    .bind(event_type)
    .bind(payload)
    .bind(status)
    .bind(attempts)
    .bind(response_code)
    .bind(last_error)
    .bind(delivered_at)
    .execute(db)
    .await;
}
