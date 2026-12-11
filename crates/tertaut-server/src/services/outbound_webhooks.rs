use std::time::Duration;

use chrono::Utc;
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::services::{
    email::send_vendor_webhook_fail_email, package_proxy::validate_safe_external_url,
};

type HmacSha256 = Hmac<Sha256>;

fn sign_payload(secret: &str, body: &[u8]) -> String {
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return String::new();
    };
    mac.update(body);
    hex::encode(mac.finalize().into_bytes())
}

pub async fn run_retry_worker(db: PgPool, http: reqwest::Client) {
    let mut ticker = tokio::time::interval(Duration::from_secs(60));
    loop {
        ticker.tick().await;
        retry_pending_deliveries(db.clone(), http.clone()).await;
    }
}

pub async fn retry_pending_deliveries(db: PgPool, http: reqwest::Client) {
    let Ok(rows) = sqlx::query(
        r#"
        SELECT d.id, d.webhook_id, d.app_id, d.event_type, d.payload, w.target_url, w.secret
        FROM outbound_webhook_deliveries d
        JOIN outbound_webhooks w ON w.id = d.webhook_id
        WHERE d.status IN ('PENDING', 'FAILED')
          AND d.attempts < 12
          AND d.created_at > NOW() - INTERVAL '7 days'
          AND w.enabled = TRUE
        ORDER BY d.created_at ASC
        LIMIT 100
        "#,
    )
    .fetch_all(&db)
    .await
    else {
        return;
    };

    for r in rows {
        let delivery_id: Uuid = r.get("id");
        let webhook_id: Uuid = r.get("webhook_id");
        let app_id: String = r.get("app_id");
        let target_url: String = r.get("target_url");
        let event_type: String = r.get("event_type");
        let payload: Value = r.get("payload");
        let secret: Option<String> = r.get("secret");
        attempt_delivery(
            &db,
            &http,
            DeliveryAttemptCtx {
                delivery_id,
                webhook_id,
                app_id: &app_id,
                target_url: &target_url,
                event_type: &event_type,
                body_json: &payload,
                secret: secret.as_deref(),
            },
        )
        .await;
    }
}

async fn maybe_notify_vendor_webhook_failure(
    db: &PgPool,
    http: &reqwest::Client,
    webhook_id: Uuid,
    app_id: &str,
    target_url: &str,
    event_type: &str,
    error_msg: &str,
) {
    let row = sqlx::query(
        r#"
        SELECT b.email
        FROM outbound_webhooks ow
        JOIN projects p ON p.id = ow.app_id
        JOIN builders b ON b.id = p.builder_id
        WHERE ow.id = $1
          AND b.notify_on_webhook_fail = TRUE
          AND (ow.last_failure_notified_at IS NULL OR ow.last_failure_notified_at < NOW() - INTERVAL '1 hour')
        LIMIT 1
        "#,
    )
    .bind(webhook_id)
    .fetch_optional(db)
    .await;

    let Ok(Some(r)) = row else {
        return;
    };
    let vendor_email: String = r.get("email");
    let _ =
        sqlx::query("UPDATE outbound_webhooks SET last_failure_notified_at = NOW() WHERE id = $1")
            .bind(webhook_id)
            .execute(db)
            .await;
    if let Err(err) = send_vendor_webhook_fail_email(
        http,
        &vendor_email,
        app_id,
        target_url,
        event_type,
        error_msg,
    )
    .await
    {
        tracing::warn!(%err, app_id, "gagal mengirim email peringatan kegagalan webhook");
    }
}

struct DeliveryAttemptCtx<'a> {
    delivery_id: Uuid,
    webhook_id: Uuid,
    app_id: &'a str,
    target_url: &'a str,
    event_type: &'a str,
    body_json: &'a Value,
    secret: Option<&'a str>,
}

async fn attempt_delivery(
    db: &PgPool,
    http: &reqwest::Client,
    ctx: DeliveryAttemptCtx<'_>,
) -> (String, Option<i32>, Option<String>) {
    let DeliveryAttemptCtx {
        delivery_id,
        webhook_id,
        app_id,
        target_url,
        event_type,
        body_json,
        secret,
    } = ctx;
    if let Err(err) = validate_safe_external_url(target_url).await {
        let err_str = err.to_string();
        update_delivery(db, delivery_id, "BLOCKED", 1, None, Some(&err_str)).await;
        return ("BLOCKED".into(), None, Some(err_str));
    }

    let Ok(body_bytes) = serde_json::to_vec(body_json) else {
        update_delivery(
            db,
            delivery_id,
            "FAILED",
            1,
            None,
            Some("serialization error"),
        )
        .await;
        return ("FAILED".into(), None, Some("serialization error".into()));
    };

    let mut status_str = "FAILED".to_string();
    let mut resp_code: Option<i32> = None;
    let mut last_err: Option<String> = None;
    let mut attempts_used = 0i32;

    for attempt in 1..=3 {
        attempts_used = attempt;
        let mut req = http
            .post(target_url)
            .header("content-type", "application/json")
            .header("x-tertaut-event", event_type)
            .body(body_bytes.clone());

        if let Some(sec) = secret.filter(|s| !s.is_empty()) {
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

    update_delivery(
        db,
        delivery_id,
        &status_str,
        attempts_used,
        resp_code,
        last_err.as_deref(),
    )
    .await;
    if status_str != "DELIVERED" {
        let err_detail = last_err.as_deref().unwrap_or(&status_str);
        maybe_notify_vendor_webhook_failure(
            db, http, webhook_id, app_id, target_url, event_type, err_detail,
        )
        .await;
    }
    (status_str, resp_code, last_err)
}

pub fn dispatch_outbound_event(
    db: PgPool,
    http: reqwest::Client,
    app_id: String,
    event_type: String,
    payload: Value,
) {
    tokio::spawn(async move {
        if let Err(err) =
            deliver_matching_webhooks(&db, &http, &app_id, &event_type, &payload, None).await
        {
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
    for r in rows {
        let webhook_id: Uuid = r.get("id");
        let target_url: String = r.get("target_url");
        let filter: String = r.get("event_filter");
        let secret: Option<String> = r.get("secret");

        if only_webhook_id.is_none()
            && filter != "*"
            && !filter.split(',').any(|f| f.trim() == event_type)
        {
            continue;
        }

        let delivery_id =
            insert_pending_delivery(db, webhook_id, app_id, event_type, &body_json).await;
        last_result = attempt_delivery(
            db,
            http,
            DeliveryAttemptCtx {
                delivery_id,
                webhook_id,
                app_id,
                target_url: &target_url,
                event_type,
                body_json: &body_json,
                secret: secret.as_deref(),
            },
        )
        .await;
    }

    Ok(last_result)
}

async fn insert_pending_delivery(
    db: &PgPool,
    webhook_id: Uuid,
    app_id: &str,
    event_type: &str,
    payload: &Value,
) -> Uuid {
    let id = Uuid::now_v7();
    let _ = sqlx::query(
        r#"
        INSERT INTO outbound_webhook_deliveries
            (id, webhook_id, app_id, event_type, payload, status, attempts)
        VALUES ($1, $2, $3, $4, $5, 'PENDING', 0)
        "#,
    )
    .bind(id)
    .bind(webhook_id)
    .bind(app_id)
    .bind(event_type)
    .bind(payload)
    .execute(db)
    .await;
    id
}

async fn update_delivery(
    db: &PgPool,
    delivery_id: Uuid,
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
        UPDATE outbound_webhook_deliveries
        SET status = $2,
            attempts = outbound_webhook_deliveries.attempts + $3,
            response_code = $4,
            last_error = $5,
            delivered_at = $6
        WHERE id = $1
        "#,
    )
    .bind(delivery_id)
    .bind(status)
    .bind(attempts)
    .bind(response_code)
    .bind(last_error)
    .bind(delivered_at)
    .execute(db)
    .await;
}
