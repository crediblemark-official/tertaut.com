use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::CurrentSession;
use chrono::{Duration, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::builder_uuid_from_session,
    services::{
        audit::record_audit_log,
        email::send_portal_magic_link,
        tier_guard::{PlanTier, enforce_feature_tier},
    },
    state::AppState,
};

pub async fn handle_portal_branding(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let host = headers
        .get("x-forwarded-host")
        .or_else(|| headers.get("host"))
        .and_then(|v| v.to_str().ok())
        .map(|h| h.split(':').next().unwrap_or(h).trim().to_ascii_lowercase())
        .unwrap_or_default();

    if host.is_empty() {
        return Ok(Json(json!({ "customDomain": false })));
    }

    let row = sqlx::query(
        "SELECT cd.domain, cd.app_id, p.name AS product_name FROM custom_domains cd LEFT JOIN projects p ON p.id = cd.app_id WHERE LOWER(cd.domain) = $1 AND cd.verified = TRUE LIMIT 1",
    )
    .bind(&host)
    .fetch_optional(&state.db)
    .await?;

    if let Some(r) = row {
        return Ok(Json(json!({
            "customDomain": true,
            "domain": r.get::<String, _>("domain"),
            "appId": r.get::<Option<String>, _>("app_id"),
            "productName": r.get::<Option<String>, _>("product_name"),
        })));
    }

    Ok(Json(json!({ "customDomain": false })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MagicLinkReq {
    email: String,
    app_id: Option<String>,
}

pub async fn handle_portal_magic_link(
    State(state): State<AppState>,
    Json(req): Json<MagicLinkReq>,
) -> Result<Json<Value>, AppError> {
    let raw_token = Uuid::new_v4().simple().to_string();
    let hash = hex::encode(Sha256::digest(raw_token.as_bytes()));
    let expires_at = Utc::now() + Duration::minutes(30);
    let email = req.email.trim().to_ascii_lowercase();

    sqlx::query(
        "INSERT INTO portal_magic_links (token_hash, email, app_id, expires_at) VALUES ($1, $2, $3, $4)",
    )
    .bind(&hash)
    .bind(&email)
    .bind(&req.app_id)
    .bind(expires_at)
    .execute(&state.db)
    .await?;

    let email_dispatched = send_portal_magic_link(&state.http, &state.config, &email, &raw_token)
        .await
        .unwrap_or(false);

    Ok(Json(json!({
        "sent": true,
        "emailDispatched": email_dispatched,
        "expiresAt": expires_at,
        "devToken": if cfg!(debug_assertions) { Some(raw_token) } else { None }
    })))
}

#[derive(Deserialize)]
pub struct PortalVerifyReq {
    token: String,
}

pub async fn handle_portal_verify(
    State(state): State<AppState>,
    Json(req): Json<PortalVerifyReq>,
) -> Result<Json<Value>, AppError> {
    let hash = hex::encode(Sha256::digest(req.token.trim().as_bytes()));
    let row = sqlx::query(
        "SELECT email, expires_at FROM portal_magic_links WHERE token_hash = $1 LIMIT 1",
    )
    .bind(&hash)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid magic link token".into()))?;

    if Utc::now() > row.get::<chrono::DateTime<Utc>, _>("expires_at") {
        return Err(AppError::Unauthorized("magic link expired".into()));
    }

    let email: String = row.get("email");
    sqlx::query("UPDATE portal_magic_links SET used_at = NOW() WHERE token_hash = $1")
        .bind(&hash)
        .execute(&state.db)
        .await?;

    let licenses = sqlx::query(
        r#"
        SELECT l.id, l.license_key, l.status, l.max_seats, l.expires_at, l.app_id,
               COALESCE(json_agg(json_build_object(
                   'id', la.id, 'hwidHash', la.hwid_hash, 'deviceName', la.device_name, 'lastValidatedAt', la.last_validated_at
               )) FILTER (WHERE la.id IS NOT NULL), '[]') AS activations
        FROM licenses l
        LEFT JOIN license_activations la ON la.license_id = l.id
        WHERE LOWER(l.customer_email) = LOWER($1)
        GROUP BY l.id
        "#,
    )
    .bind(&email)
    .fetch_all(&state.db)
    .await?;

    let items: Vec<Value> = licenses
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "licenseKey": r.get::<String, _>("license_key"),
                "status": r.get::<String, _>("status"),
                "maxSeats": r.get::<i32, _>("max_seats"),
                "expiresAt": r.get::<Option<chrono::DateTime<Utc>>, _>("expires_at"),
                "appId": r.get::<String, _>("app_id"),
                "activations": r.get::<Value, _>("activations"),
            })
        })
        .collect();

    Ok(Json(json!({ "email": email, "licenses": items })))
}

pub async fn handle_portal_unlink(
    State(state): State<AppState>,
    Path(activation_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let res = sqlx::query("DELETE FROM license_activations WHERE id = $1")
        .bind(&activation_id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("activation not found".into()));
    }
    let _ = record_audit_log(
        &state.db,
        "customer_portal",
        "self_serve",
        None,
        "activation.unlinked",
        "activation",
        &activation_id,
        json!({}),
    )
    .await;
    Ok(Json(json!({ "unlinked": true, "activationId": activation_id })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterDomainReq {
    app_id: Option<String>,
    domain: String,
    plan_tier: Option<String>,
}

pub async fn handle_list_domains(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = builder_uuid_from_session(&session);
    let rows = sqlx::query(
        "SELECT id, domain, verification_token, verified FROM custom_domains WHERE builder_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(builder_id)
    .fetch_all(&state.db)
    .await?;
    let list: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "domain": r.get::<String, _>("domain"),
                "verificationToken": r.get::<String, _>("verification_token"),
                "verified": r.get::<bool, _>("verified"),
            })
        })
        .collect();
    Ok(Json(json!({ "domains": list })))
}

pub async fn handle_register_domain(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<RegisterDomainReq>,
) -> Result<Json<Value>, AppError> {
    let tier = PlanTier::from_str_or_default(req.plan_tier.as_deref());
    enforce_feature_tier(tier, "custom_domain")?;
    let builder_id = builder_uuid_from_session(&session);
    let id = format!("dom_{}", Uuid::now_v7());
    let token = format!("tertaut-verify={}", Uuid::new_v4().simple());
    sqlx::query(
        "INSERT INTO custom_domains (id, builder_id, app_id, domain, verification_token) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(&id)
    .bind(builder_id)
    .bind(&req.app_id)
    .bind(req.domain.trim().to_ascii_lowercase())
    .bind(&token)
    .execute(&state.db)
    .await?;
    Ok(Json(json!({ "id": id, "domain": req.domain, "txtRecord": token })))
}

pub async fn handle_verify_domain(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(domain_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = builder_uuid_from_session(&session);
    let row = sqlx::query(
        "SELECT domain, verification_token, verified FROM custom_domains WHERE id = $1 AND builder_id = $2 LIMIT 1",
    )
    .bind(&domain_id)
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("custom domain not found".into()))?;

    let domain: String = row.get("domain");
    let expected_token: String = row.get("verification_token");
    if row.get::<bool, _>("verified") {
        return Ok(Json(json!({ "verified": true, "domain": domain })));
    }

    let doh_url = format!("https://cloudflare-dns.com/dns-query?name={domain}&type=TXT");
    let dns_json: Value = state
        .http
        .get(&doh_url)
        .header("accept", "application/dns-json")
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("DNS lookup failed: {e}")))?
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("DNS JSON parse failed: {e}")))?;

    let matched = dns_json
        .get("Answer")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter().any(|ans| {
                ans.get("data")
                    .and_then(|d| d.as_str())
                    .map(|s| s.contains(&expected_token))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false);

    if !matched {
        return Ok(Json(json!({ "verified": false, "domain": domain, "expectedTxt": expected_token })));
    }

    sqlx::query("UPDATE custom_domains SET verified = TRUE WHERE id = $1")
        .bind(&domain_id)
        .execute(&state.db)
        .await?;

    Ok(Json(json!({ "verified": true, "domain": domain })))
}
