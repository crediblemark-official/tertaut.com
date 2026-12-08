use axum::{
    Json,
    extract::{Path, State},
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
    services::tier_guard::{enforce_feature_tier, resolve_vendor_tier},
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
            return Err(AppError::BadRequest(
                "format hostname domain tidak valid".into(),
            ));
        }
    }
    Ok(domain)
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
    Ok(Json(
        json!({ "id": id, "domain": clean_domain, "txtRecord": token }),
    ))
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
        return Ok(Json(
            json!({ "verified": false, "domain": domain, "expectedTxt": expected_token }),
        ));
    }

    sqlx::query("UPDATE custom_domains SET verified = TRUE WHERE id = $1")
        .bind(&domain_id)
        .execute(&state.db)
        .await?;

    Ok(Json(json!({ "verified": true, "domain": domain })))
}

pub async fn handle_domain_proxy_config(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(domain_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let row = sqlx::query(
        r#"
        SELECT cd.domain, cd.verified
        FROM custom_domains cd
        JOIN projects p ON p.id = cd.app_id
        WHERE cd.id = $1 AND p.builder_id = $2
        LIMIT 1
        "#,
    )
    .bind(&domain_id)
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("custom domain tidak ditemukan".into()))?;

    let domain: String = row.get("domain");
    let verified: bool = row.get("verified");
    let upstream = state.config.better_auth_url.trim_end_matches('/');

    let caddyfile = format!(
        "{domain} {{\n  reverse_proxy {upstream} {{\n    header_up Host {{host}}\n  }}\n}}"
    );
    let nginx = format!(
        "server {{\n  listen 443 ssl http2;\n  server_name {domain};\n  location / {{\n    proxy_pass {upstream};\n    proxy_set_header Host $host;\n    proxy_set_header X-Forwarded-Proto $scheme;\n  }}\n}}"
    );

    Ok(Json(json!({
        "status": "BETA",
        "domain": domain,
        "verified": verified,
        "caddyfile": caddyfile,
        "nginx": nginx,
    })))
}
