use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::{CurrentSession, OptionalSession};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id, resolve_builder_id_from_user},
    services::{
        licensing::{IssueLicenseRequest, issue_license},
        tier_guard::{enforce_feature_tier, resolve_vendor_tier},
    },
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateResellerReq {
    name: String,
    contact_email: String,
    tier_level: Option<i32>,
    allocated_seats: i32,
    commission_bps: Option<i32>,
}

pub async fn handle_list_resellers(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = sqlx::query(
        "SELECT id, parent_builder_id, name, contact_email, tier_level, allocated_seats, used_seats, active, commission_bps FROM reseller_orgs WHERE parent_builder_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(builder_id)
    .fetch_all(&state.db)
    .await?;

    let list: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "parentBuilderId": r.get::<Uuid, _>("parent_builder_id"),
                "name": r.get::<String, _>("name"),
                "contactEmail": r.get::<String, _>("contact_email"),
                "tierLevel": r.get::<i32, _>("tier_level"),
                "allocatedSeats": r.get::<i32, _>("allocated_seats"),
                "usedSeats": r.get::<i32, _>("used_seats"),
                "active": r.get::<bool, _>("active"),
                "commissionBps": r.get::<i32, _>("commission_bps"),
            })
        })
        .collect();
    Ok(Json(json!({ "resellers": list })))
}

pub async fn handle_create_reseller(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<CreateResellerReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let tier = resolve_vendor_tier(&state.db, builder_id).await?;
    enforce_feature_tier(tier, "reseller_portal")?;

    let id = format!("rsl_{}", Uuid::now_v7());
    let raw_key = format!(
        "rsl_key_{}{}",
        Uuid::new_v4().simple(),
        Uuid::new_v4().simple()
    );
    let key_hash = hex::encode(Sha256::digest(raw_key.as_bytes()));
    let commission_bps = req.commission_bps.unwrap_or(2000).clamp(0, 10_000);

    sqlx::query(
        "INSERT INTO reseller_orgs (id, parent_builder_id, name, contact_email, tier_level, allocated_seats, api_key_hash, commission_bps) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(&id)
    .bind(builder_id)
    .bind(req.name.trim())
    .bind(req.contact_email.trim())
    .bind(req.tier_level.unwrap_or(1))
    .bind(req.allocated_seats.max(0))
    .bind(&key_hash)
    .bind(commission_bps)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "id": id,
        "name": req.name,
        "commissionBps": commission_bps,
        "resellerApiKey": raw_key,
    })))
}

pub async fn handle_delete_reseller(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(reseller_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let res = sqlx::query("DELETE FROM reseller_orgs WHERE id = $1 AND parent_builder_id = $2")
        .bind(&reseller_id)
        .bind(builder_id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("reseller tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true, "id": reseller_id })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResellerIssueReq {
    app_id: String,
    customer_email: String,
    max_seats: Option<i32>,
}

pub async fn handle_reseller_issue(
    session: OptionalSession<AppAuthSchema>,
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(reseller_id): Path<String>,
    Json(req): Json<ResellerIssueReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = if let Some(sess) = &session.0 {
        let uid = sess
            .user
            .id
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::Unauthorized("sesi tidak valid".into()))?;
        let email = sess.user.email.typed().ok().and_then(|o| o.clone());
        let bid = resolve_builder_id_from_user(&state.db, uid, email.as_deref()).await?;
        assert_product_owner(&state.db, bid, &req.app_id).await?;
        bid
    } else {
        let raw_key = headers
            .get("x-tertaut-reseller-key")
            .and_then(|v| v.to_str().ok())
            .or_else(|| {
                headers
                    .get("authorization")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.strip_prefix("Bearer "))
            })
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                AppError::Unauthorized("sesi vendor atau x-tertaut-reseller-key diperlukan".into())
            })?;
        let key_hash = hex::encode(Sha256::digest(raw_key.as_bytes()));
        let parent_bid: Uuid = sqlx::query_scalar(
            "SELECT parent_builder_id FROM reseller_orgs WHERE id = $1 AND api_key_hash = $2 AND active = TRUE LIMIT 1",
        )
        .bind(&reseller_id)
        .bind(&key_hash)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("invalid reseller key".into()))?;
        assert_product_owner(&state.db, parent_bid, &req.app_id).await?;
        parent_bid
    };

    let seats = req.max_seats.unwrap_or(1).max(1);

    let (gross_amount_cents, currency) = {
        let price_row = sqlx::query(
            "SELECT amount_idr, amount_usd_cents FROM product_prices WHERE app_id = $1 AND active = TRUE ORDER BY sort_order ASC LIMIT 1",
        )
        .bind(&req.app_id)
        .fetch_optional(&state.db)
        .await?;
        if let Some(pr) = price_row {
            let idr: i64 = pr.get("amount_idr");
            let usd: i64 = pr.get("amount_usd_cents");
            if idr > 0 {
                (idr.saturating_mul(i64::from(seats)), "IDR".to_string())
            } else {
                (usd.saturating_mul(i64::from(seats)), "USD".to_string())
            }
        } else {
            let proj_row =
                sqlx::query("SELECT price_cents, currency FROM projects WHERE id = $1 LIMIT 1")
                    .bind(&req.app_id)
                    .fetch_optional(&state.db)
                    .await?;
            if let Some(p) = proj_row {
                let price: i64 = p.get("price_cents");
                let cur: String = p.get("currency");
                (
                    price.max(0).saturating_mul(i64::from(seats)),
                    cur.trim().to_ascii_uppercase(),
                )
            } else {
                (0, "IDR".to_string())
            }
        }
    };

    let mut tx = state.db.begin().await?;

    let updated = sqlx::query(
        r#"
        UPDATE reseller_orgs
        SET used_seats = used_seats + $3
        WHERE id = $1 AND parent_builder_id = $2 AND active = TRUE
          AND (used_seats + $3) <= allocated_seats
        RETURNING id, allocated_seats, used_seats, commission_bps
        "#,
    )
    .bind(&reseller_id)
    .bind(builder_id)
    .bind(seats)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::Forbidden("reseller seat quota exceeded or org not found".into()))?;

    let commission_bps: i32 = updated.get("commission_bps");

    let issued = issue_license(
        &state.db,
        IssueLicenseRequest {
            app_id: req.app_id.clone(),
            customer_email: req.customer_email.clone(),
            license_type: Some("node_locked".into()),
            max_seats: Some(seats),
            grace_period_days: Some(7),
            domain_binding: None,
            expires_in_days: None,
            maintenance_days: None,
            features: None,
            mode: Some("live".into()),
        },
    )
    .await?;

    let commission_amount_cents =
        gross_amount_cents.saturating_mul(i64::from(commission_bps)) / 10_000;
    let license_key = issued
        .get("licenseKey")
        .and_then(|v| v.as_str())
        .map(str::to_string);

    sqlx::query(
        r#"
        INSERT INTO reseller_commission_entries
            (id, reseller_id, parent_builder_id, app_id, customer_email, seats, gross_amount_cents, commission_bps, commission_amount_cents, currency, entry_type, status, reference_id)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'EARNED', 'ACCRUED', $11)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(&reseller_id)
    .bind(builder_id)
    .bind(&req.app_id)
    .bind(req.customer_email.trim())
    .bind(seats)
    .bind(gross_amount_cents)
    .bind(commission_bps)
    .bind(commission_amount_cents)
    .bind(&currency)
    .bind(license_key.as_deref())
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    let _ = crate::services::audit::record_audit_log(
        &state.db,
        "reseller",
        &reseller_id,
        Some(&req.app_id),
        "reseller.issue",
        "license",
        &req.customer_email,
        json!({
            "seats": seats,
            "usedSeats": updated.get::<i32, _>("used_seats"),
            "commissionBps": commission_bps,
            "grossAmountCents": gross_amount_cents,
            "commissionAmountCents": commission_amount_cents,
            "currency": currency,
        }),
    )
    .await;

    Ok(Json(json!({
        "resellerId": updated.get::<String, _>("id"),
        "usedSeats": updated.get::<i32, _>("used_seats"),
        "allocatedSeats": updated.get::<i32, _>("allocated_seats"),
        "commissionBps": commission_bps,
        "grossAmountCents": gross_amount_cents,
        "commissionAmountCents": commission_amount_cents,
        "currency": currency,
        "license": issued,
    })))
}

fn extract_reseller_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-tertaut-reseller-key")
        .and_then(|v| v.to_str().ok())
        .or_else(|| {
            headers
                .get("authorization")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.strip_prefix("Bearer "))
        })
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub async fn handle_reseller_me(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let raw_key = extract_reseller_key(&headers)
        .ok_or_else(|| AppError::Unauthorized("x-tertaut-reseller-key diperlukan".into()))?;
    let key_hash = hex::encode(Sha256::digest(raw_key.as_bytes()));
    let r = sqlx::query(
        r#"
        SELECT id, parent_builder_id, name, contact_email, tier_level, allocated_seats, used_seats, commission_bps, active
        FROM reseller_orgs
        WHERE api_key_hash = $1 AND active = TRUE
        LIMIT 1
        "#,
    )
    .bind(&key_hash)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("reseller API key tidak valid atau nonaktif".into()))?;

    let parent_builder_id: Uuid = r.get("parent_builder_id");
    let products = sqlx::query(
        "SELECT id, name, slug FROM projects WHERE builder_id = $1 ORDER BY created_at DESC",
    )
    .bind(parent_builder_id)
    .fetch_all(&state.db)
    .await?;

    let product_list: Vec<Value> = products
        .into_iter()
        .map(|p| {
            json!({
                "id": p.get::<String, _>("id"),
                "name": p.get::<String, _>("name"),
                "slug": p.get::<String, _>("slug"),
            })
        })
        .collect();

    Ok(Json(json!({
        "status": "BETA",
        "reseller": {
            "id": r.get::<String, _>("id"),
            "name": r.get::<String, _>("name"),
            "contactEmail": r.get::<String, _>("contact_email"),
            "tierLevel": r.get::<i32, _>("tier_level"),
            "allocatedSeats": r.get::<i32, _>("allocated_seats"),
            "usedSeats": r.get::<i32, _>("used_seats"),
            "commissionBps": r.get::<i32, _>("commission_bps"),
        },
        "products": product_list,
    })))
}

async fn fetch_commission_ledger(db: &sqlx::PgPool, reseller_id: &str) -> Result<Value, AppError> {
    let by_currency_rows = sqlx::query(
        r#"
        SELECT
            currency,
            COALESCE(SUM(CASE WHEN entry_type = 'EARNED' AND status != 'CANCELLED' THEN commission_amount_cents ELSE 0 END), 0)::BIGINT AS earned,
            COALESCE(SUM(CASE WHEN entry_type = 'PAYOUT' AND status IN ('PENDING', 'PAID') THEN ABS(commission_amount_cents) ELSE 0 END), 0)::BIGINT AS paid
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

pub async fn handle_list_reseller_commissions(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(reseller_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let exists: Option<String> = sqlx::query_scalar(
        "SELECT id FROM reseller_orgs WHERE id = $1 AND parent_builder_id = $2 LIMIT 1",
    )
    .bind(&reseller_id)
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?;
    if exists.is_none() {
        return Err(AppError::NotFound("reseller tidak ditemukan".into()));
    }
    Ok(Json(
        fetch_commission_ledger(&state.db, &reseller_id).await?,
    ))
}

pub async fn handle_reseller_me_commissions(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let raw_key = extract_reseller_key(&headers)
        .ok_or_else(|| AppError::Unauthorized("x-tertaut-reseller-key diperlukan".into()))?;
    let key_hash = hex::encode(Sha256::digest(raw_key.as_bytes()));
    let reseller_id: String = sqlx::query_scalar(
        "SELECT id FROM reseller_orgs WHERE api_key_hash = $1 AND active = TRUE LIMIT 1",
    )
    .bind(&key_hash)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("reseller API key tidak valid atau nonaktif".into()))?;
    Ok(Json(
        fetch_commission_ledger(&state.db, &reseller_id).await?,
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResellerCommissionPayoutReq {
    amount_cents: i64,
    currency: Option<String>,
    reference: Option<String>,
}

pub async fn handle_pay_reseller_commission(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(reseller_id): Path<String>,
    Json(req): Json<ResellerCommissionPayoutReq>,
) -> Result<Json<Value>, AppError> {
    if req.amount_cents <= 0 {
        return Err(AppError::BadRequest("amountCents harus > 0".into()));
    }
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let mut tx = state.db.begin().await?;

    let row = sqlx::query(
        "SELECT id, contact_email, commission_bps FROM reseller_orgs WHERE id = $1 AND parent_builder_id = $2 FOR UPDATE",
    )
    .bind(&reseller_id)
    .bind(builder_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| AppError::NotFound("reseller tidak ditemukan".into()))?;

    let contact_email: String = row.get("contact_email");
    let commission_bps: i32 = row.get("commission_bps");

    let currency = req
        .currency
        .as_deref()
        .map(|c| c.trim().to_ascii_uppercase())
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "IDR".to_string());

    let totals = sqlx::query(
        r#"
        SELECT
            COALESCE(SUM(CASE WHEN entry_type = 'EARNED' AND status != 'CANCELLED' THEN commission_amount_cents ELSE 0 END), 0)::BIGINT AS earned,
            COALESCE(SUM(CASE WHEN entry_type = 'PAYOUT' AND status IN ('PENDING', 'PAID') THEN ABS(commission_amount_cents) ELSE 0 END), 0)::BIGINT AS paid
        FROM reseller_commission_entries
        WHERE reseller_id = $1 AND currency = $2
        "#,
    )
    .bind(&reseller_id)
    .bind(&currency)
    .fetch_one(&mut *tx)
    .await?;

    let available = totals
        .get::<i64, _>("earned")
        .saturating_sub(totals.get::<i64, _>("paid"));
    if req.amount_cents > available {
        return Err(AppError::Conflict(format!(
            "saldo komisi {currency} tidak mencukupi: tersedia {available}, diminta {}",
            req.amount_cents
        )));
    }

    let entry_id = Uuid::now_v7();
    let payout_id = Uuid::now_v7();
    let payout_status = if state.config.sandbox_mode {
        "PAID"
    } else {
        "PENDING"
    };

    sqlx::query(
        r#"
        INSERT INTO payout_requests (id, user_id, destination_type, destination_label, amount_cents, currency, status)
        VALUES ($1, $2, 'bank_local', $3, $4, $5, $6)
        "#,
    )
    .bind(payout_id)
    .bind(&reseller_id)
    .bind(&contact_email)
    .bind(req.amount_cents)
    .bind(&currency)
    .bind(payout_status)
    .execute(&mut *tx)
    .await?;

    let ref_str = req
        .reference
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| payout_id.to_string());

    sqlx::query(
        r#"
        INSERT INTO reseller_commission_entries
            (id, reseller_id, parent_builder_id, app_id, customer_email, seats, gross_amount_cents, commission_bps, commission_amount_cents, currency, entry_type, status, reference_id)
        VALUES ($1, $2, $3, 'reseller_payout', $4, 0, 0, $5, $6, $7, 'PAYOUT', $8, $9)
        "#,
    )
    .bind(entry_id)
    .bind(&reseller_id)
    .bind(builder_id)
    .bind(&contact_email)
    .bind(commission_bps)
    .bind(-req.amount_cents)
    .bind(&currency)
    .bind(payout_status)
    .bind(&ref_str)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    let _ = crate::services::audit::record_audit_log(
        &state.db,
        "builder",
        &builder_id.to_string(),
        None,
        "reseller.commission_payout",
        "reseller_org",
        &reseller_id,
        json!({
            "entryId": entry_id,
            "payoutId": payout_id,
            "amountCents": req.amount_cents,
            "currency": currency,
            "status": payout_status,
            "reference": ref_str,
        }),
    )
    .await;

    Ok(Json(json!({
        "ok": true,
        "entryId": entry_id,
        "payoutId": payout_id,
        "resellerId": reseller_id,
        "currency": currency,
        "status": payout_status,
        "paidAmountCents": req.amount_cents,
        "remainingBalanceCents": available - req.amount_cents,
    })))
}
