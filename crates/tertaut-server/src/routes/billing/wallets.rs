use axum::{
    Json,
    extract::{Query, State},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id},
    services::audit::record_audit_log,
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletQuery {
    app_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletTopupReq {
    app_id: String,
    customer_email: String,
    credits: i64,
    payment_reference: Option<String>,
    reason: Option<String>,
    idempotency_key: Option<String>,
}

pub async fn handle_list_wallets(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<WalletQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
        sqlx::query(
            "SELECT id, app_id, customer_email, balance_credits, updated_at FROM credit_wallets WHERE app_id = $1 ORDER BY updated_at DESC LIMIT 100",
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT cw.id, cw.app_id, cw.customer_email, cw.balance_credits, cw.updated_at
            FROM credit_wallets cw
            JOIN projects p ON p.id = cw.app_id
            WHERE p.builder_id = $1
            ORDER BY cw.updated_at DESC
            LIMIT 100
            "#,
        )
        .bind(builder_id)
        .fetch_all(&state.db)
        .await?
    };
    let wallets: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "appId": r.get::<String, _>("app_id"),
                "customerEmail": r.get::<String, _>("customer_email"),
                "balanceCredits": r.get::<i64, _>("balance_credits"),
                "updatedAt": r.get::<chrono::DateTime<chrono::Utc>, _>("updated_at").to_rfc3339(),
            })
        })
        .collect();
    Ok(Json(json!({ "wallets": wallets })))
}

pub async fn handle_topup_wallet(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<WalletTopupReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    if req.credits <= 0 {
        return Err(AppError::BadRequest("credits harus > 0".into()));
    }
    let payment_ref = req
        .payment_reference
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if !state.config.sandbox_mode {
        let Some(ref_str) = payment_ref else {
            return Err(AppError::Forbidden(
                "top-up wallet di produksi wajib menyertakan paymentReference terverifikasi".into(),
            ));
        };

        let ledger_verified: Option<Uuid> = sqlx::query_scalar(
            r#"
            SELECT id FROM billing_ledger_entries
            WHERE app_id = $1
              AND gross_amount_cents > 0
              AND (external_event_id = $2 OR id::text = $2 OR license_key = $2)
            LIMIT 1
            "#,
        )
        .bind(req.app_id.trim())
        .bind(ref_str)
        .fetch_optional(&state.db)
        .await?;

        if ledger_verified.is_none() {
            return Err(AppError::Forbidden(
                "paymentReference tidak ditemukan sebagai transaksi sukses di billing_ledger_entries untuk produk ini".into(),
            ));
        }

        let already_used: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM credit_wallet_transactions WHERE app_id = $1 AND payment_reference = $2 LIMIT 1",
        )
        .bind(req.app_id.trim())
        .bind(ref_str)
        .fetch_optional(&state.db)
        .await?;

        if already_used.is_some() {
            return Err(AppError::Conflict(
                "paymentReference sudah pernah digunakan untuk top-up wallet".into(),
            ));
        }
    }

    let email = req.customer_email.trim().to_ascii_lowercase();
    let app_id = req.app_id.trim();
    let idem = req
        .idempotency_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let mut tx = state.db.begin().await?;

    if let Some(idem_key) = idem {
        let already: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM credit_wallet_transactions WHERE app_id = $1 AND tx_type = 'TOPUP' AND idempotency_key = $2 LIMIT 1",
        )
        .bind(app_id)
        .bind(idem_key)
        .fetch_optional(&mut *tx)
        .await?;
        if already.is_some() {
            let current_bal: i64 = sqlx::query_scalar(
                "SELECT balance_credits FROM credit_wallets WHERE app_id = $1 AND customer_email = $2 LIMIT 1",
            )
            .bind(app_id)
            .bind(&email)
            .fetch_optional(&mut *tx)
            .await?
            .unwrap_or(0);
            tx.rollback().await?;
            return Ok(Json(
                json!({ "ok": true, "deduplicated": true, "balanceCredits": current_bal }),
            ));
        }
    }

    let tx_res = sqlx::query(
        r#"
        INSERT INTO credit_wallet_transactions
            (id, app_id, customer_email, tx_type, credits_delta, payment_reference, idempotency_key, reason)
        VALUES ($1, $2, $3, 'TOPUP', $4, $5, $6, $7)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(app_id)
    .bind(&email)
    .bind(req.credits)
    .bind(payment_ref)
    .bind(idem)
    .bind(req.reason.as_deref())
    .execute(&mut *tx)
    .await;

    if let Err(sqlx::Error::Database(db_err)) = &tx_res
        && db_err.code().as_deref() == Some("23505")
    {
        return Err(AppError::Conflict(
            "top-up wallet gagal karena duplikasi paymentReference atau idempotencyKey".into(),
        ));
    }
    tx_res?;

    let id = Uuid::now_v7();
    let balance: i64 = sqlx::query_scalar(
        r#"
        INSERT INTO credit_wallets (id, app_id, customer_email, balance_credits, updated_at)
        VALUES ($1, $2, $3, $4, NOW())
        ON CONFLICT (app_id, customer_email) DO UPDATE
        SET balance_credits = credit_wallets.balance_credits + EXCLUDED.balance_credits,
            updated_at = NOW()
        RETURNING balance_credits
        "#,
    )
    .bind(id)
    .bind(app_id)
    .bind(&email)
    .bind(req.credits)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    let _ = record_audit_log(
        &state.db,
        "builder",
        &builder_id.to_string(),
        Some(app_id),
        "wallet.topup",
        "credit_wallet",
        &email,
        json!({
            "credits": req.credits,
            "balanceAfter": balance,
            "paymentReference": payment_ref,
            "reason": req.reason,
            "idempotencyKey": req.idempotency_key,
        }),
    )
    .await;

    Ok(Json(json!({ "ok": true, "balanceCredits": balance })))
}

pub async fn handle_debit_wallet(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<WalletTopupReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    if req.credits <= 0 {
        return Err(AppError::BadRequest("credits harus > 0".into()));
    }

    let email = req.customer_email.trim().to_ascii_lowercase();
    let app_id = req.app_id.trim();
    let idem = req
        .idempotency_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let mut tx = state.db.begin().await?;

    if let Some(idem_key) = idem {
        let already: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM credit_wallet_transactions WHERE app_id = $1 AND tx_type = 'DEBIT' AND idempotency_key = $2 LIMIT 1",
        )
        .bind(app_id)
        .bind(idem_key)
        .fetch_optional(&mut *tx)
        .await?;
        if already.is_some() {
            let current_bal: i64 = sqlx::query_scalar(
                "SELECT balance_credits FROM credit_wallets WHERE app_id = $1 AND customer_email = $2 LIMIT 1",
            )
            .bind(app_id)
            .bind(&email)
            .fetch_optional(&mut *tx)
            .await?
            .unwrap_or(0);
            tx.rollback().await?;
            return Ok(Json(
                json!({ "ok": true, "deduplicated": true, "balanceCredits": current_bal }),
            ));
        }
    }

    let balance: Option<i64> = sqlx::query_scalar(
        r#"
        UPDATE credit_wallets
        SET balance_credits = balance_credits - $3,
            updated_at = NOW()
        WHERE app_id = $1
          AND customer_email = $2
          AND balance_credits >= $3
        RETURNING balance_credits
        "#,
    )
    .bind(app_id)
    .bind(&email)
    .bind(req.credits)
    .fetch_optional(&mut *tx)
    .await?;

    let Some(new_bal) = balance else {
        tx.rollback().await?;
        return Err(AppError::BadRequest(
            "saldo kredit tidak mencukupi atau wallet tidak ditemukan".into(),
        ));
    };

    sqlx::query(
        r#"
        INSERT INTO credit_wallet_transactions
            (id, app_id, customer_email, tx_type, credits_delta, idempotency_key, reason)
        VALUES ($1, $2, $3, 'DEBIT', $4, $5, $6)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(app_id)
    .bind(&email)
    .bind(-req.credits)
    .bind(idem)
    .bind(req.reason.as_deref())
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    let _ = record_audit_log(
        &state.db,
        "builder",
        &builder_id.to_string(),
        Some(req.app_id.trim()),
        "wallet.debit",
        "credit_wallet",
        &email,
        json!({
            "credits": req.credits,
            "balanceAfter": new_bal,
            "reason": req.reason,
            "idempotencyKey": req.idempotency_key,
        }),
    )
    .await;

    Ok(Json(json!({ "ok": true, "balanceCredits": new_bal })))
}
