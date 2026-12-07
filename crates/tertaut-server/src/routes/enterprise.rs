use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue},
};
use better_auth::integrations::axum::{CurrentSession, OptionalSession};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id, resolve_builder_id_from_user},
    services::{
        audit::{list_audit_logs_for_builder, verify_audit_chain},
        licensing::{IssueLicenseRequest, issue_license},
        outbound_webhooks::deliver_single_webhook_test,
        package_proxy::validate_safe_external_url,
        tier_guard::{enforce_feature_tier, resolve_vendor_tier},
    },
    state::AppState,
};

fn compare_semver(latest: &str, current: &str) -> std::cmp::Ordering {
    let parse = |s: &str| -> Vec<u64> {
        s.trim()
            .trim_start_matches('v')
            .split(['.', '-', '+'])
            .take(3)
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect()
    };
    let mut a = parse(latest);
    let mut b = parse(current);
    while a.len() < 3 {
        a.push(0);
    }
    while b.len() < 3 {
        b.push(0);
    }
    a.cmp(&b)
}

async fn resolve_scim_builder(
    db: &PgPool,
    session: &OptionalSession<AppAuthSchema>,
    headers: &HeaderMap,
) -> Result<Uuid, AppError> {
    if let Some(tok) = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let hash = hex::encode(Sha256::digest(tok.as_bytes()));
        if let Some(bid) = sqlx::query_scalar::<_, Uuid>(
            "SELECT builder_id FROM scim_tokens WHERE token_hash = $1 LIMIT 1",
        )
        .bind(&hash)
        .fetch_optional(db)
        .await?
        {
            return Ok(bid);
        }
        return Err(AppError::Unauthorized("SCIM bearer token tidak valid".into()));
    }

    if let Some(sess) = &session.0 {
        let uid = sess
            .user
            .id
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| AppError::Unauthorized("sesi tidak valid".into()))?;
        let email = sess.user.email.typed().ok().and_then(|o| o.clone());
        return resolve_builder_id_from_user(db, uid, email.as_deref()).await;
    }

    Err(AppError::Unauthorized("SCIM Bearer token atau sesi dashboard diperlukan".into()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateResellerReq {
    name: String,
    contact_email: String,
    tier_level: Option<i32>,
    allocated_seats: i32,
}

pub async fn handle_list_resellers(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = sqlx::query(
        "SELECT id, parent_builder_id, name, contact_email, tier_level, allocated_seats, used_seats, active FROM reseller_orgs WHERE parent_builder_id = $1 ORDER BY created_at DESC LIMIT 100",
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

pub async fn handle_create_reseller(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<CreateResellerReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let tier = resolve_vendor_tier(&state.db, builder_id).await?;
    enforce_feature_tier(tier, "reseller_portal")?;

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
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(reseller_id): Path<String>,
    Json(req): Json<ResellerIssueReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    let seats = req.max_seats.unwrap_or(1).max(1);

    let updated = sqlx::query(
        r#"
        UPDATE reseller_orgs
        SET used_seats = used_seats + $3
        WHERE id = $1 AND parent_builder_id = $2 AND active = TRUE
          AND (used_seats + $3) <= allocated_seats
        RETURNING id, allocated_seats, used_seats
        "#,
    )
    .bind(&reseller_id)
    .bind(builder_id)
    .bind(seats)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Forbidden("reseller seat quota exceeded or org not found".into()))?;

    let issued = issue_license(
        &state.db,
        IssueLicenseRequest {
            app_id: req.app_id,
            customer_email: req.customer_email,
            license_type: Some("node_locked".into()),
            max_seats: Some(seats),
            grace_period_days: Some(7),
            domain_binding: None,
            expires_in_days: None,
            maintenance_days: None,
            features: None,
        },
    )
    .await?;

    Ok(Json(json!({
        "resellerId": updated.get::<String, _>("id"),
        "usedSeats": updated.get::<i32, _>("used_seats"),
        "allocatedSeats": updated.get::<i32, _>("allocated_seats"),
        "license": issued,
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditQuery {
    app_id: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

pub async fn handle_audit_logs(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AuditQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
    }
    let logs = list_audit_logs_for_builder(
        &state.db,
        builder_id,
        q.app_id.as_deref().filter(|s| !s.trim().is_empty()),
        q.limit.unwrap_or(50),
        q.offset.unwrap_or(0),
    )
    .await?;
    Ok(Json(json!({ "logs": logs })))
}

pub async fn handle_verify_audit_chain(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let result = verify_audit_chain(&state.db).await?;
    Ok(Json(result))
}

pub async fn handle_saml_metadata(State(state): State<AppState>) -> axum::response::Response {
    let base = state.config.better_auth_url.trim_end_matches('/');
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- Tertaut SAML 2.0 SP Metadata (LAB) -->
<md:EntityDescriptor xmlns:md="urn:oasis:names:tc:SAML:2.0:metadata" entityID="{base}/v1/enterprise/saml/metadata">
  <md:SPSSODescriptor protocolSupportEnumeration="urn:oasis:names:tc:SAML:2.0:protocol">
    <md:AssertionConsumerService Binding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-POST" Location="{base}/api/auth/sso/saml2/callback" index="1"/>
  </md:SPSSODescriptor>
</md:EntityDescriptor>"#
    );
    let mut resp = axum::response::Response::new(axum::body::Body::from(xml));
    resp.headers_mut().insert(
        axum::http::header::CONTENT_TYPE,
        HeaderValue::from_static("application/samlmetadata+xml"),
    );
    resp
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertSamlConfigReq {
    idp_entity_id: String,
    idp_sso_url: String,
    idp_certificate_pem: String,
    enabled: Option<bool>,
}

pub async fn handle_get_saml_config(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let row = sqlx::query(
        "SELECT idp_entity_id, idp_sso_url, idp_certificate_pem, enabled, updated_at FROM saml_configs WHERE builder_id = $1 LIMIT 1",
    )
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?;

    let base = state.config.better_auth_url.trim_end_matches('/');
    let config = row.map(|r| {
        json!({
            "idpEntityId": r.get::<String, _>("idp_entity_id"),
            "idpSsoUrl": r.get::<String, _>("idp_sso_url"),
            "idpCertificatePem": r.get::<String, _>("idp_certificate_pem"),
            "enabled": r.get::<bool, _>("enabled"),
            "updatedAt": r.get::<DateTime<Utc>, _>("updated_at"),
        })
    });

    Ok(Json(json!({
        "status": "LAB",
        "spEntityId": format!("{base}/v1/enterprise/saml/metadata"),
        "acsUrl": format!("{base}/api/auth/sso/saml2/callback"),
        "config": config,
    })))
}

pub async fn handle_upsert_saml_config(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpsertSamlConfigReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    if !req.idp_sso_url.trim().is_empty() {
        let _ = validate_safe_external_url(&req.idp_sso_url).await?;
    }

    sqlx::query(
        r#"
        INSERT INTO saml_configs (builder_id, idp_entity_id, idp_sso_url, idp_certificate_pem, enabled, updated_at)
        VALUES ($1, $2, $3, $4, $5, NOW())
        ON CONFLICT (builder_id) DO UPDATE
        SET idp_entity_id = EXCLUDED.idp_entity_id,
            idp_sso_url = EXCLUDED.idp_sso_url,
            idp_certificate_pem = EXCLUDED.idp_certificate_pem,
            enabled = EXCLUDED.enabled,
            updated_at = NOW()
        "#,
    )
    .bind(builder_id)
    .bind(req.idp_entity_id.trim())
    .bind(req.idp_sso_url.trim())
    .bind(req.idp_certificate_pem.trim())
    .bind(req.enabled.unwrap_or(false))
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "saved": true })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateScimTokenReq {
    label: String,
}

pub async fn handle_list_scim_tokens(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = sqlx::query(
        "SELECT id, label, created_at FROM scim_tokens WHERE builder_id = $1 ORDER BY created_at DESC",
    )
    .bind(builder_id)
    .fetch_all(&state.db)
    .await?;

    let tokens: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "label": r.get::<String, _>("label"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at"),
            })
        })
        .collect();
    Ok(Json(json!({ "tokens": tokens })))
}

pub async fn handle_create_scim_token(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<CreateScimTokenReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let id = Uuid::now_v7();
    let raw_token = format!("scim_{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let token_hash = hex::encode(Sha256::digest(raw_token.as_bytes()));

    sqlx::query(
        "INSERT INTO scim_tokens (id, builder_id, label, token_hash) VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(builder_id)
    .bind(req.label.trim())
    .bind(&token_hash)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "id": id.to_string(),
        "label": req.label.trim(),
        "token": raw_token,
    })))
}

pub async fn handle_delete_scim_token(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(token_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let res = sqlx::query("DELETE FROM scim_tokens WHERE id = $1 AND builder_id = $2")
        .bind(token_id)
        .bind(builder_id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("SCIM token tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true })))
}

pub async fn handle_scim_list_users(
    session: OptionalSession<AppAuthSchema>,
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_scim_builder(&state.db, &session, &headers).await?;
    let rows = sqlx::query(
        "SELECT id, user_name, display_name, active FROM scim_directory_users WHERE builder_id = $1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(builder_id)
    .fetch_all(&state.db)
    .await?;

    let resources: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
                "id": r.get::<String, _>("id"),
                "userName": r.get::<String, _>("user_name"),
                "displayName": r.get::<String, _>("display_name"),
                "active": r.get::<bool, _>("active")
            })
        })
        .collect();

    Ok(Json(json!({
        "schemas": ["urn:ietf:params:scim:api:messages:2.0:ListResponse"],
        "totalResults": resources.len(),
        "Resources": resources
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimCreateUserReq {
    user_name: String,
    display_name: Option<String>,
    active: Option<bool>,
}

pub async fn handle_scim_create_user(
    session: OptionalSession<AppAuthSchema>,
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ScimCreateUserReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_scim_builder(&state.db, &session, &headers).await?;
    let id = format!("scu_{}", Uuid::now_v7());
    let email = req.user_name.trim().to_ascii_lowercase();
    if email.is_empty() {
        return Err(AppError::BadRequest("userName wajib diisi".into()));
    }
    let name = req.display_name.unwrap_or_else(|| email.clone());
    let active = req.active.unwrap_or(true);

    sqlx::query(
        r#"
        INSERT INTO scim_directory_users (id, builder_id, user_name, display_name, active)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (builder_id, user_name) DO UPDATE
        SET display_name = EXCLUDED.display_name,
            active = EXCLUDED.active,
            updated_at = NOW()
        "#,
    )
    .bind(&id)
    .bind(builder_id)
    .bind(&email)
    .bind(&name)
    .bind(active)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "id": id,
        "userName": email,
        "displayName": name,
        "active": active
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScimUpdateUserReq {
    display_name: Option<String>,
    active: Option<bool>,
}

pub async fn handle_scim_patch_user(
    session: OptionalSession<AppAuthSchema>,
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(scim_user_id): Path<String>,
    Json(req): Json<ScimUpdateUserReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_scim_builder(&state.db, &session, &headers).await?;
    let row = sqlx::query(
        r#"
        UPDATE scim_directory_users
        SET display_name = COALESCE($3, display_name),
            active = COALESCE($4, active),
            updated_at = NOW()
        WHERE id = $1 AND builder_id = $2
        RETURNING id, user_name, display_name, active
        "#,
    )
    .bind(&scim_user_id)
    .bind(builder_id)
    .bind(req.display_name.as_deref())
    .bind(req.active)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("SCIM user tidak ditemukan".into()))?;

    Ok(Json(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "id": row.get::<String, _>("id"),
        "userName": row.get::<String, _>("user_name"),
        "displayName": row.get::<String, _>("display_name"),
        "active": row.get::<bool, _>("active"),
    })))
}

pub async fn handle_scim_delete_user(
    session: OptionalSession<AppAuthSchema>,
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(scim_user_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_scim_builder(&state.db, &session, &headers).await?;
    let res = sqlx::query("DELETE FROM scim_directory_users WHERE id = $1 AND builder_id = $2")
        .bind(&scim_user_id)
        .bind(builder_id)
        .execute(&state.db)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("SCIM user tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true, "id": scim_user_id })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppFilterQuery {
    app_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateReleaseReq {
    app_id: String,
    version: String,
    platform: String,
    artifact_url: String,
    sha256: Option<String>,
    notes: Option<String>,
    requires_active_maintenance: Option<bool>,
}

pub async fn handle_list_releases(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AppFilterQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
        sqlx::query(
            "SELECT id, app_id, version, platform, artifact_url, sha256, notes, requires_active_maintenance, created_at FROM product_releases WHERE app_id = $1 ORDER BY created_at DESC LIMIT 100",
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT pr.id, pr.app_id, pr.version, pr.platform, pr.artifact_url, pr.sha256, pr.notes, pr.requires_active_maintenance, pr.created_at
            FROM product_releases pr
            JOIN projects p ON p.id = pr.app_id
            WHERE p.builder_id = $1
            ORDER BY pr.created_at DESC
            LIMIT 100
            "#,
        )
        .bind(builder_id)
        .fetch_all(&state.db)
        .await?
    };

    let releases: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "appId": r.get::<String, _>("app_id"),
                "version": r.get::<String, _>("version"),
                "platform": r.get::<String, _>("platform"),
                "artifactUrl": r.get::<String, _>("artifact_url"),
                "sha256": r.get::<Option<String>, _>("sha256"),
                "notes": r.get::<Option<String>, _>("notes"),
                "requiresActiveMaintenance": r.get::<bool, _>("requires_active_maintenance"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();
    Ok(Json(json!({ "releases": releases })))
}

pub async fn handle_create_release(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<CreateReleaseReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    let _ = validate_safe_external_url(&req.artifact_url).await?;

    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO product_releases (id, app_id, version, platform, artifact_url, sha256, notes, requires_active_maintenance) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(id)
    .bind(req.app_id.trim())
    .bind(req.version.trim())
    .bind(req.platform.trim().to_ascii_lowercase())
    .bind(req.artifact_url.trim())
    .bind(req.sha256.as_deref())
    .bind(req.notes.as_deref())
    .bind(req.requires_active_maintenance.unwrap_or(true))
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "id": id.to_string(), "created": true })))
}

pub async fn handle_delete_release(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(release_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let res = sqlx::query(
        r#"
        DELETE FROM product_releases pr
        USING projects p
        WHERE pr.app_id = p.id AND pr.id = $1 AND p.builder_id = $2
        "#,
    )
    .bind(release_id)
    .bind(builder_id)
    .execute(&state.db)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("rilis tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseCheckQuery {
    platform: Option<String>,
    current_version: Option<String>,
    license_key: Option<String>,
}

pub async fn handle_check_release_update(
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Query(q): Query<ReleaseCheckQuery>,
) -> Result<Json<Value>, AppError> {
    let platform = q.platform.unwrap_or_else(|| "windows".into()).to_ascii_lowercase();
    let row = sqlx::query(
        "SELECT version, artifact_url, sha256, notes, requires_active_maintenance FROM product_releases WHERE app_id = $1 AND platform = $2 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&app_id)
    .bind(&platform)
    .fetch_optional(&state.db)
    .await?;

    let Some(r) = row else {
        return Ok(Json(json!({ "updateAvailable": false })));
    };

    let latest_version: String = r.get("version");
    if let Some(cur) = q.current_version.as_deref().filter(|s| !s.trim().is_empty()) {
        if compare_semver(&latest_version, cur) != std::cmp::Ordering::Greater {
            return Ok(Json(json!({
                "updateAvailable": false,
                "latestVersion": latest_version,
            })));
        }
    }

    let requires_maint: bool = r.get("requires_active_maintenance");
    if requires_maint {
        let Some(key) = q.license_key.as_deref() else {
            return Err(AppError::Unauthorized("licenseKey diperlukan untuk pembaruan".into()));
        };
        let lic = sqlx::query(
            "SELECT status, expires_at, maintenance_expires_at FROM licenses WHERE app_id = $1 AND license_key = $2 LIMIT 1",
        )
        .bind(&app_id)
        .bind(key.trim())
        .fetch_optional(&state.db)
        .await?;
        let Some(lic_row) = lic else {
            return Err(AppError::Forbidden("lisensi tidak valid".into()));
        };
        let status: String = lic_row.get("status");
        if status != "ACTIVE" {
            return Err(AppError::Forbidden("lisensi tidak aktif".into()));
        }
        let now = Utc::now();
        if let Some(maint_exp) = lic_row.get::<Option<DateTime<Utc>>, _>("maintenance_expires_at") {
            if now > maint_exp {
                return Err(AppError::Forbidden("masa pemeliharaan (maintenance) lisensi berakhir".into()));
            }
        } else if let Some(exp) = lic_row.get::<Option<DateTime<Utc>>, _>("expires_at") {
            if now > exp {
                return Err(AppError::Forbidden("lisensi sudah kedaluwarsa".into()));
            }
        }
    }

    Ok(Json(json!({
        "updateAvailable": true,
        "version": latest_version,
        "url": r.get::<String, _>("artifact_url"),
        "sha256": r.get::<Option<String>, _>("sha256"),
        "notes": r.get::<Option<String>, _>("notes"),
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutboundWebhookReq {
    app_id: String,
    target_url: String,
    event_filter: Option<String>,
    secret: Option<String>,
}

pub async fn handle_list_outbound_webhooks(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AppFilterQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
        sqlx::query(
            "SELECT id, app_id, target_url, event_filter, enabled, created_at FROM outbound_webhooks WHERE app_id = $1 ORDER BY created_at DESC LIMIT 50",
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT ow.id, ow.app_id, ow.target_url, ow.event_filter, ow.enabled, ow.created_at
            FROM outbound_webhooks ow
            JOIN projects p ON p.id = ow.app_id
            WHERE p.builder_id = $1
            ORDER BY ow.created_at DESC
            LIMIT 50
            "#,
        )
        .bind(builder_id)
        .fetch_all(&state.db)
        .await?
    };

    let webhooks: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "appId": r.get::<String, _>("app_id"),
                "targetUrl": r.get::<String, _>("target_url"),
                "eventFilter": r.get::<String, _>("event_filter"),
                "enabled": r.get::<bool, _>("enabled"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();
    Ok(Json(json!({ "webhooks": webhooks })))
}

pub async fn handle_create_outbound_webhook(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<OutboundWebhookReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    let safe_url = validate_safe_external_url(&req.target_url).await?;

    let id = Uuid::now_v7();
    let secret = req
        .secret
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("whsec_{}", Uuid::new_v4().simple()));

    sqlx::query(
        "INSERT INTO outbound_webhooks (id, app_id, target_url, event_filter, secret, enabled) VALUES ($1, $2, $3, $4, $5, TRUE)",
    )
    .bind(id)
    .bind(req.app_id.trim())
    .bind(safe_url.as_str())
    .bind(req.event_filter.as_deref().unwrap_or("*"))
    .bind(&secret)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "id": id.to_string(), "secret": secret, "created": true })))
}

pub async fn handle_delete_outbound_webhook(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(webhook_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let res = sqlx::query(
        r#"
        DELETE FROM outbound_webhooks ow
        USING projects p
        WHERE ow.app_id = p.id AND ow.id = $1 AND p.builder_id = $2
        "#,
    )
    .bind(webhook_id)
    .bind(builder_id)
    .execute(&state.db)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("outbound webhook tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true })))
}

pub async fn handle_list_outbound_webhook_deliveries(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AppFilterQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
        sqlx::query(
            "SELECT id, webhook_id, app_id, event_type, status, attempts, response_code, last_error, created_at FROM outbound_webhook_deliveries WHERE app_id = $1 ORDER BY created_at DESC LIMIT 50",
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT d.id, d.webhook_id, d.app_id, d.event_type, d.status, d.attempts, d.response_code, d.last_error, d.created_at
            FROM outbound_webhook_deliveries d
            JOIN projects p ON p.id = d.app_id
            WHERE p.builder_id = $1
            ORDER BY d.created_at DESC
            LIMIT 50
            "#,
        )
        .bind(builder_id)
        .fetch_all(&state.db)
        .await?
    };

    let deliveries: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<Uuid, _>("id").to_string(),
                "webhookId": r.get::<Uuid, _>("webhook_id").to_string(),
                "appId": r.get::<String, _>("app_id"),
                "eventType": r.get::<String, _>("event_type"),
                "status": r.get::<String, _>("status"),
                "attempts": r.get::<i32, _>("attempts"),
                "responseCode": r.get::<Option<i32>, _>("response_code"),
                "lastError": r.get::<Option<String>, _>("last_error"),
                "createdAt": r.get::<DateTime<Utc>, _>("created_at").to_rfc3339(),
            })
        })
        .collect();
    Ok(Json(json!({ "deliveries": deliveries })))
}

pub async fn handle_test_outbound_webhook(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(webhook_id): Path<Uuid>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let app_id: String = sqlx::query_scalar(
        "SELECT ow.app_id FROM outbound_webhooks ow JOIN projects p ON p.id = ow.app_id WHERE ow.id = $1 AND p.builder_id = $2 LIMIT 1",
    )
    .bind(webhook_id)
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::NotFound("outbound webhook tidak ditemukan".into()))?;

    let (status, response_code, last_error) =
        deliver_single_webhook_test(&state.db, &state.http, webhook_id, &app_id).await?;

    Ok(Json(json!({
        "status": status,
        "responseCode": response_code,
        "lastError": last_error,
    })))
}

pub async fn handle_analytics_summary(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AppFilterQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let app_filter = q.app_id.as_deref().filter(|s| !s.trim().is_empty());
    if let Some(aid) = app_filter {
        assert_product_owner(&state.db, builder_id, aid).await?;
    }

    let mtr_idr: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(ble.net_amount_cents), 0)::BIGINT
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1
          AND ($2::TEXT IS NULL OR ble.app_id = $2)
          AND ble.currency = 'IDR'
          AND ble.created_at >= NOW() - INTERVAL '30 days'
        "#,
    )
    .bind(builder_id)
    .bind(app_filter)
    .fetch_one(&state.db)
    .await?;

    let mtr_usd: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(ble.net_amount_cents), 0)::BIGINT
        FROM billing_ledger_entries ble
        JOIN projects p ON p.id = ble.app_id
        WHERE p.builder_id = $1
          AND ($2::TEXT IS NULL OR ble.app_id = $2)
          AND ble.currency = 'USD'
          AND ble.created_at >= NOW() - INTERVAL '30 days'
        "#,
    )
    .bind(builder_id)
    .bind(app_filter)
    .fetch_one(&state.db)
    .await?;

    let active_activations: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM license_activations la
        JOIN licenses l ON l.id = la.license_id
        JOIN projects p ON p.id = l.app_id
        WHERE p.builder_id = $1
          AND ($2::TEXT IS NULL OR l.app_id = $2)
          AND l.status = 'ACTIVE'
        "#,
    )
    .bind(builder_id)
    .bind(app_filter)
    .fetch_one(&state.db)
    .await?;

    let active_licenses: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM licenses l
        JOIN projects p ON p.id = l.app_id
        WHERE p.builder_id = $1
          AND ($2::TEXT IS NULL OR l.app_id = $2)
          AND l.status = 'ACTIVE'
        "#,
    )
    .bind(builder_id)
    .bind(app_filter)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({
        "mtrIdr30d": mtr_idr,
        "mtrUsdCents30d": mtr_usd,
        "activeActivations": active_activations,
        "activeLicenses": active_licenses,
    })))
}
