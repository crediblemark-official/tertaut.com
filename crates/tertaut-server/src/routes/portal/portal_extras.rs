use axum::{Json, extract::State, http::HeaderMap};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::Row;

use crate::{error::AppError, state::AppState};

use super::portal_auth::extract_portal_session_email;

pub async fn handle_portal_list_invoices(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let (email, _) = extract_portal_session_email(&state.db, &headers).await?;

    let ledger_rows = sqlx::query(
        r#"
        SELECT ble.id::TEXT AS id, ble.app_id, COALESCE(p.name, ble.app_id) AS product_name,
               ble.provider, ble.gross_amount_cents, ble.currency, ble.license_key,
               ble.refunded_at, ble.created_at
        FROM billing_ledger_entries ble
        LEFT JOIN projects p ON p.id = ble.app_id
        WHERE LOWER(COALESCE(ble.customer_email, '')) = LOWER($1)
        ORDER BY ble.created_at DESC
        LIMIT 50
        "#,
    )
    .bind(&email)
    .fetch_all(&state.db)
    .await?;

    let mp_rows = sqlx::query(
        r#"
        SELECT mp.id, mp.order_id, mp.description, mp.provider, mp.amount_cents,
               mp.currency, mp.status, mp.paid_at, mp.created_at,
               COALESCE(b.name, 'Merchant') AS merchant_name
        FROM managed_payments mp
        LEFT JOIN builders b ON b.id = mp.builder_id
        WHERE LOWER(COALESCE(mp.customer_email, '')) = LOWER($1)
          AND mp.status = 'PAID'
        ORDER BY mp.created_at DESC
        LIMIT 50
        "#,
    )
    .bind(&email)
    .fetch_all(&state.db)
    .await?;

    let mut invoices: Vec<Value> = ledger_rows
        .into_iter()
        .map(|r| {
            let refunded = r.get::<Option<DateTime<Utc>>, _>("refunded_at").is_some();
            json!({
                "id": r.get::<String, _>("id"),
                "source": "license",
                "title": r.get::<String, _>("product_name"),
                "reference": r.get::<Option<String>, _>("license_key"),
                "provider": r.get::<String, _>("provider"),
                "amount": r.get::<i64, _>("gross_amount_cents"),
                "currency": r.get::<String, _>("currency"),
                "status": if refunded { "refunded" } else { "paid" },
                "createdAt": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    for r in mp_rows {
        let order_id: Option<String> = r.get("order_id");
        let desc: Option<String> = r.get("description");
        let merchant: String = r.get("merchant_name");
        invoices.push(json!({
            "id": r.get::<String, _>("id"),
            "source": "payment_link",
            "title": desc.unwrap_or_else(|| format!("{merchant} Payment")),
            "reference": order_id,
            "provider": r.get::<String, _>("provider"),
            "amount": r.get::<i64, _>("amount_cents"),
            "currency": r.get::<String, _>("currency"),
            "status": "paid",
            "createdAt": r.get::<Option<DateTime<Utc>>, _>("paid_at")
                .unwrap_or_else(|| r.get::<DateTime<Utc>, _>("created_at"))
                .to_rfc3339(),
        }));
    }

    Ok(Json(json!({ "invoices": invoices })))
}

pub async fn handle_portal_list_releases(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let (email, _) = extract_portal_session_email(&state.db, &headers).await?;

    let rows = sqlx::query(
        r#"
        SELECT DISTINCT ON (pr.id)
               pr.id::TEXT AS id, pr.app_id, COALESCE(p.name, pr.app_id) AS product_name,
               pr.version, pr.platform, pr.artifact_url, pr.sha256, pr.notes, pr.created_at
        FROM product_releases pr
        JOIN licenses l ON l.app_id = pr.app_id
        LEFT JOIN projects p ON p.id = pr.app_id
        WHERE LOWER(l.customer_email) = LOWER($1)
          AND l.status = 'ACTIVE'
          AND (l.expires_at IS NULL OR l.expires_at > NOW())
        ORDER BY pr.id, pr.created_at DESC
        LIMIT 50
        "#,
    )
    .bind(&email)
    .fetch_all(&state.db)
    .await?;

    let releases: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "appId": r.get::<String, _>("app_id"),
                "productName": r.get::<String, _>("product_name"),
                "version": r.get::<String, _>("version"),
                "platform": r.get::<String, _>("platform"),
                "artifactUrl": r.get::<String, _>("artifact_url"),
                "sha256": r.get::<Option<String>, _>("sha256"),
                "notes": r.get::<Option<String>, _>("notes"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(json!({ "releases": releases })))
}
