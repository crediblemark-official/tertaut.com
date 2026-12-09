use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::error::AppError;

pub async fn fetch_commission_ledger(
    db: &sqlx::PgPool,
    reseller_id: &str,
) -> Result<Value, AppError> {
    let by_currency_rows = sqlx::query(
        r#"
        SELECT
            currency,
            COALESCE(SUM(CASE WHEN entry_type = 'EARNED' AND status != 'CANCELLED' THEN commission_amount_cents ELSE 0 END), 0)::BIGINT AS earned,
            COALESCE(SUM(CASE WHEN entry_type = 'PAYOUT' AND status IN ('PENDING', 'PROCESSING', 'PAID') THEN ABS(commission_amount_cents) ELSE 0 END), 0)::BIGINT AS paid
        FROM reseller_commission_entries
        WHERE reseller_id = $1
        GROUP BY currency
        ORDER BY currency ASC
        "#,
    )
    .bind(reseller_id)
    .fetch_all(db)
    .await?;

    let mut balances_by_currency = serde_json::Map::new();
    for r in by_currency_rows {
        let cur: String = r.get("currency");
        let earned: i64 = r.get("earned");
        let paid: i64 = r.get("paid");
        balances_by_currency.insert(
            cur,
            json!({
                "totalEarnedCents": earned,
                "totalPaidCents": paid,
                "availableBalanceCents": earned.saturating_sub(paid),
            }),
        );
    }

    let rows = sqlx::query(
        r#"
        SELECT id, app_id, customer_email, seats, gross_amount_cents, commission_bps, commission_amount_cents, currency, entry_type, status, reference_id, created_at
        FROM reseller_commission_entries
        WHERE reseller_id = $1
        ORDER BY created_at DESC
        LIMIT 100
        "#,
    )
    .bind(reseller_id)
    .fetch_all(db)
    .await?;

    let entries: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id"),
                "appId": r.get::<String, _>("app_id"),
                "customerEmail": r.get::<String, _>("customer_email"),
                "seats": r.get::<i32, _>("seats"),
                "grossAmountCents": r.get::<i64, _>("gross_amount_cents"),
                "commissionBps": r.get::<i32, _>("commission_bps"),
                "commissionAmountCents": r.get::<i64, _>("commission_amount_cents"),
                "currency": r.get::<String, _>("currency"),
                "entryType": r.get::<String, _>("entry_type"),
                "status": r.get::<String, _>("status"),
                "referenceId": r.get::<Option<String>, _>("reference_id"),
                "createdAt": r.get::<chrono::DateTime<chrono::Utc>, _>("created_at"),
            })
        })
        .collect();

    Ok(json!({
        "resellerId": reseller_id,
        "balancesByCurrency": balances_by_currency,
        "entries": entries,
    }))
}
