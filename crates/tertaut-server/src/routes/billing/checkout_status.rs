use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;

use crate::{
    error::AppError,
    services::checkout_sessions::{CHECKOUT_TTL_SECS, verify_ticket},
    state::AppState,
};

#[derive(Deserialize)]
pub struct CheckoutStatusQuery {
    ticket: Option<String>,
}

/// `GET /v1/checkout/status/{transaction_id}?ticket=...`
/// The ticket is issued by `POST /v1/checkout/session`; the license key is only
/// returned once the session is PAID.
pub async fn handle_checkout_status(
    State(state): State<AppState>,
    Path(transaction_id): Path<String>,
    Query(q): Query<CheckoutStatusQuery>,
) -> Result<Json<Value>, AppError> {
    let ticket = q.ticket.as_deref().map(str::trim).unwrap_or("");
    let now = chrono::Utc::now();
    if !verify_ticket(
        &state.config.better_auth_secret,
        &transaction_id,
        ticket,
        now.timestamp(),
    ) {
        return Err(AppError::Unauthorized(
            "ticket checkout tidak valid atau kedaluwarsa".into(),
        ));
    }

    let row = sqlx::query(
        r#"
        SELECT app_id, price_id, amount_cents, currency, checkout_url, mode, status,
               license_key, created_at, paid_at
        FROM checkout_sessions WHERE id = $1
        "#,
    )
    .bind(&transaction_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("transaksi checkout tidak ditemukan".into()))?;

    let created_at: chrono::DateTime<chrono::Utc> = row.get("created_at");
    let paid_at: Option<chrono::DateTime<chrono::Utc>> = row.get("paid_at");
    let stored: String = row.get("status");
    let status = if stored == "PENDING" && (now - created_at).num_seconds() > CHECKOUT_TTL_SECS {
        "EXPIRED".to_string()
    } else {
        stored
    };
    let mode: String = row.get("mode");
    let license_key: Option<String> = if status == "PAID" {
        row.get("license_key")
    } else {
        None
    };

    Ok(Json(json!({
        "success": true,
        "transactionId": transaction_id,
        "paymentStatus": status,
        "licenseKey": license_key,
        "appId": row.get::<String, _>("app_id"),
        "priceId": row.get::<Option<String>, _>("price_id"),
        "amount": row.get::<i64, _>("amount_cents"),
        "currency": row.get::<String, _>("currency"),
        "checkoutUrl": row.get::<Option<String>, _>("checkout_url"),
        "mode": if mode == "sandbox" { "sandbox" } else if mode == "test" { "test" } else { "live" },
        "paidAt": paid_at.map(|d| d.to_rfc3339()),
    })))
}
