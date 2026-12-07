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
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id},
    services::{
        audit::record_audit_log,
        email::send_portal_magic_link,
        tier_guard::{enforce_feature_tier, resolve_vendor_tier},
    },
    state::AppState,
};

fn validate_domain_hostname(raw: &str) -> Result<String, AppError> {
    let domain = raw.trim().to_ascii_lowercase();
    if domain.is_empty()
        || domain.len() > 253
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
        || domain.contains("..")
    {
        return Err(AppError::BadRequest("format domain tidak valid".into()));
    }
    for label in domain.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(AppError::BadRequest("format hostname domain tidak valid".into()));
        }
    }
    Ok(domain)
}

async fn extract_portal_session_email(
    db: &PgPool,
    headers: &HeaderMap,
) -> Result<(String, String), AppError> {
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("sesi portal diperlukan (Bearer token)".into()))?;

    let token_hash = hex::encode(Sha256::digest(token.as_bytes()));
    let row = sqlx::query(
        "SELECT email FROM portal_sessions WHERE token_hash = $1 AND expires_at > NOW() LIMIT 1",
    )
    .bind(&token_hash)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("sesi portal tidak valid atau sudah kedaluwarsa".into()))?;

    Ok((row.get("email"), token_hash))
}

async fn fetch_portal_licenses_for_email(db: &PgPool, email: &str) -> Result<Vec<Value>, AppError> {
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
        ORDER BY l.created_at DESC
        "#,
    )
    .bind(email)
    .fetch_all(db)
    .await?;

    Ok(licenses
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
        .collect())
}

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
    let email = req.email.trim().to_ascii_lowercase();
    if !email.contains('@') {
        return Err(AppError::BadRequest("alamat email tidak valid".into()));
    }

    let recent_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM portal_magic_links WHERE LOWER(email) = $1 AND created_at > NOW() - INTERVAL '5 minutes'",
    )
    .bind(&email)
    .fetch_one(&state.db)
    .await?;
    if recent_count >= 5 {
        return Err(AppError::BadRequest(
            "terlalu banyak permintaan tautan masuk, coba lagi beberapa menit".into(),
        ));
    }

    let raw_token = Uuid::new_v4().simple().to_string();
    let hash = hex::encode(Sha256::digest(raw_token.as_bytes()));
    let expires_at = Utc::now() + Duration::minutes(30);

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
        "devToken": if state.config.sandbox_mode { Some(raw_token) } else { None }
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
        r#"
        UPDATE portal_magic_links
        SET used_at = NOW()
        WHERE token_hash = $1 AND used_at IS NULL AND expires_at > NOW()
        RETURNING email, app_id
        "#,
    )
    .bind(&hash)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("tautan masuk tidak valid, sudah dipakai, atau kedaluwarsa".into()))?;

    let email: String = row.get("email");
    let app_id: Option<String> = row.get("app_id");

    let session_token = format!("ps_{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let session_hash = hex::encode(Sha256::digest(session_token.as_bytes()));
    let session_expires = Utc::now() + Duration::hours(24);

    sqlx::query(
        "INSERT INTO portal_sessions (token_hash, email, app_id, expires_at) VALUES ($1, $2, $3, $4)",
    )
    .bind(&session_hash)
    .bind(&email)
    .bind(&app_id)
    .bind(session_expires)
    .execute(&state.db)
    .await?;

    let items = fetch_portal_licenses_for_email(&state.db, &email).await?;

    Ok(Json(json!({
        "verified": true,
        "email": email,
        "portalSessionToken": session_token,
        "expiresAt": session_expires,
        "licenses": items
    })))
}

pub async fn handle_portal_list_licenses(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let (email, _) = extract_portal_session_email(&state.db, &headers).await?;
    let items = fetch_portal_licenses_for_email(&state.db, &email).await?;
    Ok(Json(json!({ "email": email, "licenses": items })))
}

pub async fn handle_portal_logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    if let Ok((_, token_hash)) = extract_portal_session_email(&state.db, &headers).await {
        let _ = sqlx::query("DELETE FROM portal_sessions WHERE token_hash = $1")
            .bind(&token_hash)
            .execute(&state.db)
            .await;
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn handle_portal_unlink(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(activation_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let (email, _) = extract_portal_session_email(&state.db, &headers).await?;

    let res = sqlx::query(
        r#"
        DELETE FROM license_activations la
        USING licenses l
        WHERE la.license_id = l.id
          AND la.id = $1
          AND LOWER(l.customer_email) = LOWER($2)
        "#,
    )
    .bind(&activation_id)
    .bind(&email)
    .execute(&state.db)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(
            "aktivasi perangkat tidak ditemukan atau bukan milik akun Anda".into(),
        ));
    }

    let _ = record_audit_log(
        &state.db,
        "customer_portal",
        &email,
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
}

pub async fn handle_list_domains(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = sqlx::query(
        "SELECT id, app_id, domain, verification_token, verified FROM custom_domains WHERE builder_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(builder_id)
    .fetch_all(&state.db)
    .await?;
    let list: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "appId": r.get::<Option<String>, _>("app_id"),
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
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let tier = resolve_vendor_tier(&state.db, builder_id).await?;
    enforce_feature_tier(tier, "custom_domain")?;

    if let Some(aid) = req.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
    }
    let clean_domain = validate_domain_hostname(&req.domain)?;

    let id = format!("dom_{}", Uuid::now_v7());
    let token = format!("tertaut-verify={}", Uuid::new_v4().simple());
    sqlx::query(
        "INSERT INTO custom_domains (id, builder_id, app_id, domain, verification_token) VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(&id)
    .bind(builder_id)
    .bind(&req.app_id)
    .bind(&clean_domain)
    .bind(&token)
    .execute(&state.db)
    .await?;
    Ok(Json(json!({ "id": id, "domain": clean_domain, "txtRecord": token })))
}

pub async fn handle_delete_domain(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(domain_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let res = sqlx::query("DELETE FROM custom_domains WHERE id = $1 AND builder_id = $2")
        .bind(&domain_id)
        .bind(builder_id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("custom domain not found".into()));
    }
    Ok(Json(json!({ "deleted": true, "id": domain_id })))
}

pub async fn handle_verify_domain(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(domain_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let row = sqlx::query(
        "SELECT domain, verification_token, verified FROM custom_domains WHERE id = $1 AND builder_id = $2 LIMIT 1",
    )
    .bind(&domain_id)
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("custom domain not found".into()))?;

    let raw_domain: String = row.get("domain");
    let domain = validate_domain_hostname(&raw_domain)?;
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
