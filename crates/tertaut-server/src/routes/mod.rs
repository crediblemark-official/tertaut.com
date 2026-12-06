use axum::{
    Json, Router,
    body::Bytes,
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::{delete, get, post},
};
use better_auth::integrations::axum::{AxumIntegration, CurrentSession};
use chrono::{Duration, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::Row;
use tertaut_core::UsageMeterBatch;
use tower_http::services::{ServeDir, ServeFile};
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    services::{
        audit::{list_audit_logs, record_audit_log},
        billing_connectors::{
            BillingProvider, process_provider_webhook, verify_hmac_sha256_hex,
        },
        email::send_portal_magic_link,
        licensing::{
            ActivateRequest, CreateProductRequest, FloatingHeartbeatRequest, IssueLicenseRequest,
            activate_license, airgap_exchange, create_product, ensure_product_signing_key,
            floating_heartbeat, issue_license, list_licenses, list_products, revoke_license,
            sync_metering_batch,
        },
        migrator::{ImportLicensesRequest, import_legacy_licenses},
        package_proxy::proxy_package_request,
        tier_guard::{PlanTier, enforce_feature_tier},
    },
    state::AppState,
};

pub fn build_router(state: AppState) -> Router {
    let auth_router = state.auth.clone().axum_router_with_state::<AppState>();

    let dist = &state.config.web_dist_dir;
    let dashboard_spa = ServeDir::new(format!("{dist}/dashboard"))
        .not_found_service(ServeFile::new(format!("{dist}/dashboard/index.html")));
    let panel_spa = ServeDir::new(format!("{dist}/panel"))
        .not_found_service(ServeFile::new(format!("{dist}/panel/index.html")));
    let pay_spa = ServeDir::new(format!("{dist}/pay"))
        .not_found_service(ServeFile::new(format!("{dist}/pay/index.html")));
    let web_site = ServeDir::new(dist)
        .not_found_service(ServeFile::new(format!("{dist}/404.html")));

    Router::new()
        .route("/health", get(health_check))
        .nest("/api/auth", auth_router)
        // Products & Licenses Control Plane
        .route("/v1/products", get(handle_list_products).post(handle_create_product))
        .route("/v1/products/{app_id}/public-key", get(handle_get_public_key))
        .route("/v1/licenses", get(handle_list_licenses).post(handle_issue_license))
        .route("/v1/licenses/{license_id}/revoke", post(handle_revoke_license))
        // Licensing & Metering v1
        .route("/v1/licenses/activate", post(handle_activate))
        .route("/v1/licenses/floating/heartbeat", post(handle_floating_heartbeat))
        .route("/v1/licenses/airgap/exchange", post(handle_airgap_exchange))
        .route("/v1/metering/sync", post(handle_metering_sync))
        .route("/v1/metering/summary", get(handle_metering_summary))
        // White-Label Self-Serve Customer Portal
        .route("/v1/portal/magic-link", post(handle_portal_magic_link))
        .route("/v1/portal/verify", post(handle_portal_verify))
        .route("/v1/portal/activations/{activation_id}", delete(handle_portal_unlink))
        // Reseller Multi-Tier Portal
        .route("/v1/reseller/orgs", get(handle_list_resellers).post(handle_create_reseller))
        // Custom Domains
        .route("/v1/domains", get(handle_list_domains).post(handle_register_domain))
        .route("/v1/domains/{domain_id}/verify", post(handle_verify_domain))
        // Dual-Track Billing Connectors & Package Proxy Config
        .route("/v1/billing-connectors", get(handle_list_billing_connectors).post(handle_upsert_billing_connector))
        .route("/v1/proxy-upstreams", get(handle_list_proxy_upstreams).post(handle_upsert_proxy_upstream))
        // Dual-Track Billing Webhooks (Mayar, Xendit, Midtrans, Stripe, Polar, Paddle, Creem)
        .route("/v1/webhooks/{provider}/{app_id}", post(handle_billing_webhook))
        // 1-Click Migrator (Lemon Squeezy, Polar, Keygen)
        .route("/v1/migrator/import", post(handle_migrator_import))
        // License-Gated Package Proxy (npm, cargo, composer, docker, github)
        .route("/proxy/{ecosystem}/{app_id}/{*subpath}", get(handle_package_proxy))
        // Immutable Audit Logs
        .route("/v1/audit-logs", get(handle_audit_logs))
        // Unified Astro + Vue Frontend
        .nest_service("/dashboard", dashboard_spa)
        .nest_service("/panel", panel_spa)
        .nest_service("/pay", pay_spa)
        .fallback_service(web_site)
        .with_state(state)
}

async fn health_check(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.db)
        .await?;
    Ok(Json(json!({
        "ok": true,
        "service": "tertaut-server",
        "version": env!("CARGO_PKG_VERSION"),
        "engine": "rust-axum-sqlx-ed25519"
    })))
}

async fn handle_activate(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ActivateRequest>,
) -> Result<Json<Value>, AppError> {
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or(s).trim().to_string());
    let resp = activate_license(&state.db, req, ip).await?;
    Ok(Json(serde_json::to_value(resp).map_err(anyhow::Error::from)?))
}

async fn handle_floating_heartbeat(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<FloatingHeartbeatRequest>,
) -> Result<Json<Value>, AppError> {
    let tier = PlanTier::from_str_or_default(
        headers.get("x-tertaut-tier").and_then(|v| v.to_str().ok()),
    );
    enforce_feature_tier(tier, "floating")?;
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or(s).trim().to_string());
    let resp = floating_heartbeat(&state.db, req, ip).await?;
    Ok(Json(serde_json::to_value(resp).map_err(anyhow::Error::from)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AirGapExchangeReq {
    challenge_token: String,
    plan_tier: Option<String>,
}

async fn handle_airgap_exchange(
    State(state): State<AppState>,
    Json(req): Json<AirGapExchangeReq>,
) -> Result<Json<Value>, AppError> {
    let tier = PlanTier::from_str_or_default(req.plan_tier.as_deref());
    enforce_feature_tier(tier, "airgap")?;
    let response_token = airgap_exchange(&state.db, &req.challenge_token).await?;
    Ok(Json(json!({ "responseToken": response_token })))
}

async fn handle_metering_sync(
    State(state): State<AppState>,
    Json(batch): Json<UsageMeterBatch>,
) -> Result<Json<Value>, AppError> {
    let synced = sync_metering_batch(&state.db, batch).await?;
    Ok(Json(json!({ "ok": true, "syncedEvents": synced })))
}

async fn handle_get_public_key(
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let (_, public_key_b64) = ensure_product_signing_key(&state.db, &app_id).await?;
    Ok(Json(json!({
        "appId": app_id,
        "algorithm": "Ed25519",
        "publicKeyB64": public_key_b64
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MagicLinkReq {
    email: String,
    app_id: Option<String>,
}

async fn handle_portal_magic_link(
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
struct PortalVerifyReq {
    token: String,
}

async fn handle_portal_verify(
    State(state): State<AppState>,
    Json(req): Json<PortalVerifyReq>,
) -> Result<Json<Value>, AppError> {
    let hash = hex::encode(Sha256::digest(req.token.trim().as_bytes()));
    let row = sqlx::query(
        "SELECT email, app_id, expires_at, used_at FROM portal_magic_links WHERE token_hash = $1 LIMIT 1",
    )
    .bind(&hash)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid magic link token".into()))?;

    let expires_at: chrono::DateTime<Utc> = row.get("expires_at");
    if Utc::now() > expires_at {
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
                   'id', la.id,
                   'hwidHash', la.hwid_hash,
                   'deviceName', la.device_name,
                   'lastValidatedAt', la.last_validated_at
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

async fn handle_portal_unlink(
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
struct CreateResellerReq {
    name: String,
    contact_email: String,
    tier_level: Option<i32>,
    allocated_seats: i32,
    plan_tier: Option<String>,
}

fn builder_uuid_from_session(session: &CurrentSession<AppAuthSchema>) -> Uuid {
    let uid = session.user.id.as_str().unwrap_or("anonymous");
    Uuid::parse_str(uid).unwrap_or_else(|_| Uuid::new_v5(&Uuid::NAMESPACE_OID, uid.as_bytes()))
}

async fn handle_list_resellers(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = builder_uuid_from_session(&session);
    let rows = sqlx::query(
        "SELECT id, parent_builder_id, name, contact_email, tier_level, allocated_seats, used_seats, active, created_at FROM reseller_orgs WHERE parent_builder_id = $1 ORDER BY created_at DESC LIMIT 100",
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
            })
        })
        .collect();
    Ok(Json(json!({ "resellers": list })))
}

async fn handle_create_reseller(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<CreateResellerReq>,
) -> Result<Json<Value>, AppError> {
    let tier = PlanTier::from_str_or_default(req.plan_tier.as_deref());
    enforce_feature_tier(tier, "reseller_portal")?;
    let builder_id = builder_uuid_from_session(&session);
    let id = format!("rsl_{}", Uuid::now_v7());
    sqlx::query(
        "INSERT INTO reseller_orgs (id, parent_builder_id, name, contact_email, tier_level, allocated_seats) VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(&id)
    .bind(builder_id)
    .bind(req.name.trim())
    .bind(req.contact_email.trim())
    .bind(req.tier_level.unwrap_or(1))
    .bind(req.allocated_seats.max(0))
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "id": id, "name": req.name })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RegisterDomainReq {
    app_id: Option<String>,
    domain: String,
    plan_tier: Option<String>,
}

async fn handle_list_domains(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = builder_uuid_from_session(&session);
    let rows = sqlx::query(
        "SELECT id, builder_id, app_id, domain, verification_token, verified, created_at FROM custom_domains WHERE builder_id = $1 ORDER BY created_at DESC LIMIT 100",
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

async fn handle_register_domain(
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

async fn handle_billing_webhook(
    State(state): State<AppState>,
    Path((provider_str, app_id)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, AppError> {
    let provider = BillingProvider::parse(&provider_str)?;

    if let Some(secret) = sqlx::query_scalar::<_, String>(
        "SELECT webhook_secret FROM billing_connectors WHERE provider = $1 AND enabled = TRUE LIMIT 1",
    )
    .bind(provider.as_str())
    .fetch_optional(&state.db)
    .await?
    {
        if !secret.is_empty() {
            if let Some(sig) = headers
                .get("x-tertaut-signature")
                .or_else(|| headers.get("x-webhook-signature"))
                .and_then(|v| v.to_str().ok())
            {
                if !verify_hmac_sha256_hex(&secret, &body, sig) {
                    return Err(AppError::Unauthorized("invalid webhook signature".into()));
                }
            }
        }
    }

    let payload: Value = serde_json::from_slice(&body)
        .map_err(|e| AppError::BadRequest(format!("invalid webhook JSON: {e}")))?;
    let event_id = payload
        .get("id")
        .or_else(|| payload.get("event_id"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let event_type = payload
        .get("type")
        .or_else(|| payload.get("event"))
        .and_then(|v| v.as_str())
        .unwrap_or("payment.completed")
        .to_string();
    let customer_email = payload
        .pointer("/data/customer/email")
        .or_else(|| payload.pointer("/data/email"))
        .or_else(|| payload.get("customer_email"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let outcome = process_provider_webhook(
        &state.db,
        provider,
        &app_id,
        &event_id,
        &event_type,
        customer_email.as_deref(),
        payload,
    )
    .await?;

    Ok(Json(serde_json::to_value(outcome).map_err(anyhow::Error::from)?))
}

async fn handle_migrator_import(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<ImportLicensesRequest>,
) -> Result<Json<Value>, AppError> {
    let result = import_legacy_licenses(&state.db, req).await?;
    Ok(Json(serde_json::to_value(result).map_err(anyhow::Error::from)?))
}

async fn handle_package_proxy(
    State(state): State<AppState>,
    Path((ecosystem, app_id, subpath)): Path<(String, String, String)>,
    headers: HeaderMap,
) -> Result<axum::response::Response, AppError> {
    proxy_package_request(&state.db, &state.http, &app_id, &ecosystem, &subpath, &headers).await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AuditQuery {
    app_id: Option<String>,
    limit: Option<i64>,
}

async fn handle_audit_logs(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AuditQuery>,
) -> Result<Json<Value>, AppError> {
    let logs = list_audit_logs(&state.db, q.app_id.as_deref(), q.limit.unwrap_or(50)).await?;
    Ok(Json(json!({ "logs": logs })))
}

async fn handle_list_products(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let products = list_products(&state.db).await?;
    Ok(Json(json!({ "products": products })))
}

async fn handle_create_product(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(mut req): Json<CreateProductRequest>,
) -> Result<Json<Value>, AppError> {
    req.builder_id = builder_uuid_from_session(&session);
    let product = create_product(&state.db, req).await?;
    Ok(Json(product))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LicenseListQuery {
    app_id: Option<String>,
}

async fn handle_list_licenses(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<LicenseListQuery>,
) -> Result<Json<Value>, AppError> {
    let licenses = list_licenses(&state.db, q.app_id.as_deref()).await?;
    Ok(Json(json!({ "licenses": licenses })))
}

async fn handle_issue_license(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<IssueLicenseRequest>,
) -> Result<Json<Value>, AppError> {
    let license = issue_license(&state.db, req).await?;
    Ok(Json(license))
}

async fn handle_revoke_license(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(license_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    revoke_license(&state.db, &license_id).await?;
    Ok(Json(json!({ "revoked": true, "licenseId": license_id })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpsertBillingConnectorReq {
    provider: String,
    webhook_secret: String,
    api_key: Option<String>,
    enabled: Option<bool>,
}

async fn handle_list_billing_connectors(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = builder_uuid_from_session(&session);
    let rows = sqlx::query(
        "SELECT id, provider, track, enabled, updated_at FROM billing_connectors WHERE builder_id = $1 ORDER BY provider ASC",
    )
    .bind(builder_id)
    .fetch_all(&state.db)
    .await?;
    let connectors: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "provider": r.get::<String, _>("provider"),
                "track": r.get::<String, _>("track"),
                "enabled": r.get::<bool, _>("enabled"),
                "updatedAt": r.get::<chrono::DateTime<chrono::Utc>, _>("updated_at"),
            })
        })
        .collect();
    Ok(Json(json!({ "connectors": connectors })))
}

async fn handle_upsert_billing_connector(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpsertBillingConnectorReq>,
) -> Result<Json<Value>, AppError> {
    let provider = BillingProvider::parse(&req.provider)?;
    let builder_id = builder_uuid_from_session(&session);
    let id = format!("bcn_{}", Uuid::now_v7());
    sqlx::query(
        r#"
        INSERT INTO billing_connectors (id, builder_id, provider, track, webhook_secret, api_key, enabled)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (builder_id, provider) DO UPDATE
        SET webhook_secret = EXCLUDED.webhook_secret,
            api_key = EXCLUDED.api_key,
            enabled = EXCLUDED.enabled,
            updated_at = NOW()
        "#,
    )
    .bind(&id)
    .bind(builder_id)
    .bind(provider.as_str())
    .bind(provider.track())
    .bind(req.webhook_secret.trim())
    .bind(req.api_key.as_deref().unwrap_or("").trim())
    .bind(req.enabled.unwrap_or(true))
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "saved": true,
        "provider": provider.as_str(),
        "track": provider.track()
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpsertProxyUpstreamReq {
    app_id: String,
    ecosystem: String,
    upstream_url: String,
    upstream_token: Option<String>,
    required_feature: Option<String>,
    enabled: Option<bool>,
}

async fn handle_list_proxy_upstreams(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query(
        "SELECT id, app_id, ecosystem, upstream_url, required_feature, enabled, created_at FROM package_proxy_upstreams ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(&state.db)
    .await?;
    let upstreams: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "appId": r.get::<String, _>("app_id"),
                "ecosystem": r.get::<String, _>("ecosystem"),
                "upstreamUrl": r.get::<String, _>("upstream_url"),
                "requiredFeature": r.get::<Option<String>, _>("required_feature"),
                "enabled": r.get::<bool, _>("enabled"),
            })
        })
        .collect();
    Ok(Json(json!({ "upstreams": upstreams })))
}

async fn handle_upsert_proxy_upstream(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpsertProxyUpstreamReq>,
) -> Result<Json<Value>, AppError> {
    let eco = req.ecosystem.trim().to_ascii_lowercase();
    if !matches!(eco.as_str(), "npm" | "composer" | "cargo" | "docker" | "github") {
        return Err(AppError::BadRequest(format!("unsupported ecosystem: {eco}")));
    }
    let id = format!("pxy_{}", Uuid::now_v7());
    sqlx::query(
        r#"
        INSERT INTO package_proxy_upstreams (id, app_id, ecosystem, upstream_url, upstream_token, required_feature, enabled)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (app_id, ecosystem) DO UPDATE
        SET upstream_url = EXCLUDED.upstream_url,
            upstream_token = EXCLUDED.upstream_token,
            required_feature = EXCLUDED.required_feature,
            enabled = EXCLUDED.enabled
        "#,
    )
    .bind(&id)
    .bind(req.app_id.trim())
    .bind(&eco)
    .bind(req.upstream_url.trim())
    .bind(req.upstream_token.as_deref().unwrap_or("").trim())
    .bind(&req.required_feature)
    .bind(req.enabled.unwrap_or(true))
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "saved": true, "appId": req.app_id, "ecosystem": eco })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MeteringSummaryQuery {
    app_id: Option<String>,
}

async fn handle_metering_summary(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<MeteringSummaryQuery>,
) -> Result<Json<Value>, AppError> {
    let rows = if let Some(aid) = q.app_id {
        sqlx::query(
            r#"
            SELECT metric_key, SUM(delta)::BIGINT AS total_usage, COUNT(*)::BIGINT AS event_count
            FROM usage_metering_records
            WHERE app_id = $1
            GROUP BY metric_key
            ORDER BY total_usage DESC
            "#,
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT metric_key, SUM(delta)::BIGINT AS total_usage, COUNT(*)::BIGINT AS event_count
            FROM usage_metering_records
            GROUP BY metric_key
            ORDER BY total_usage DESC
            "#,
        )
        .fetch_all(&state.db)
        .await?
    };

    let metrics: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "metricKey": r.get::<String, _>("metric_key"),
                "totalUsage": r.get::<i64, _>("total_usage"),
                "eventCount": r.get::<i64, _>("event_count"),
            })
        })
        .collect();

    Ok(Json(json!({ "metrics": metrics })))
}

async fn handle_verify_domain(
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

    let doh_url = format!(
        "https://cloudflare-dns.com/dns-query?name={domain}&type=TXT"
    );
    let doh_resp = state
        .http
        .get(&doh_url)
        .header("accept", "application/dns-json")
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("DNS lookup failed: {e}")))?;

    let dns_json: Value = doh_resp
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
        return Ok(Json(json!({
            "verified": false,
            "domain": domain,
            "expectedTxt": expected_token
        })));
    }

    sqlx::query("UPDATE custom_domains SET verified = TRUE WHERE id = $1")
        .bind(&domain_id)
        .execute(&state.db)
        .await?;

    Ok(Json(json!({ "verified": true, "domain": domain })))
}
