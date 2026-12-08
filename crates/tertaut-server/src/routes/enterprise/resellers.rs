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
    .fetch_optional(&state.db)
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

    let _ = crate::services::audit::record_audit_log(
        &state.db,
        "reseller",
        &reseller_id,
        Some(&req.app_id),
        "reseller.issue",
        "license",
        &req.customer_email,
        json!({ "seats": seats, "usedSeats": updated.get::<i32, _>("used_seats"), "commissionBps": commission_bps }),
    )
    .await;

    Ok(Json(json!({
        "resellerId": updated.get::<String, _>("id"),
        "usedSeats": updated.get::<i32, _>("used_seats"),
        "allocatedSeats": updated.get::<i32, _>("allocated_seats"),
        "commissionBps": commission_bps,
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
