use axum::{
    Json,
    extract::{Path, Query, State},
};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD as B64_URL};
use better_auth::integrations::axum::CurrentSession;
use chrono::{DateTime, Utc};
use ed25519_dalek::Signer;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id, resolve_workspace_access},
    services::{licensing::ensure_product_signing_key, package_proxy::validate_safe_external_url},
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppFilterQuery {
    pub app_id: Option<String>,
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
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "publikasi rilis memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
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
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "penghapusan rilis memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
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
    let platform = q
        .platform
        .unwrap_or_else(|| "windows".into())
        .to_ascii_lowercase();
    let row = sqlx::query(
        "SELECT version, artifact_url, sha256, notes, requires_active_maintenance, created_at FROM product_releases WHERE app_id = $1 AND platform = $2 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&app_id)
    .bind(&platform)
    .fetch_optional(&state.db)
    .await?;

    let Some(r) = row else {
        return Ok(Json(json!({ "updateAvailable": false })));
    };

    let latest_version: String = r.get("version");
    if let Some(cur) = q
        .current_version
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        && compare_semver(&latest_version, cur) != std::cmp::Ordering::Greater
    {
        return Ok(Json(json!({
            "updateAvailable": false,
            "latestVersion": latest_version,
        })));
    }

    let requires_maint: bool = r.get("requires_active_maintenance");
    if requires_maint {
        let Some(key) = q.license_key.as_deref() else {
            return Err(AppError::Unauthorized(
                "licenseKey diperlukan untuk pembaruan".into(),
            ));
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
                return Err(AppError::Forbidden(
                    "masa pemeliharaan (maintenance) lisensi berakhir".into(),
                ));
            }
        } else if let Some(exp) = lic_row.get::<Option<DateTime<Utc>>, _>("expires_at")
            && now > exp
        {
            return Err(AppError::Forbidden("lisensi sudah kedaluwarsa".into()));
        }
    }

    let artifact_url: String = r.get("artifact_url");
    let pub_date = r.get::<DateTime<Utc>, _>("created_at").to_rfc3339();
    let (kp, public_key_b64) = ensure_product_signing_key(&state.db, &app_id).await?;
    let sign_msg = format!("{app_id}:{platform}:{latest_version}:{artifact_url}");
    let sig_b64 = B64_URL.encode(kp.signing_key().sign(sign_msg.as_bytes()).to_bytes());

    Ok(Json(json!({
        "updateAvailable": true,
        "version": latest_version,
        "url": artifact_url,
        "sha256": r.get::<Option<String>, _>("sha256"),
        "notes": r.get::<Option<String>, _>("notes"),
        "pub_date": pub_date,
        "signature": sig_b64,
        "publicKeyB64": public_key_b64,
    })))
}

pub async fn handle_release_latest_json(
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query(
        r#"
        SELECT DISTINCT ON (platform) platform, version, artifact_url, sha256, notes, created_at
        FROM product_releases
        WHERE app_id = $1
        ORDER BY platform, created_at DESC
        "#,
    )
    .bind(&app_id)
    .fetch_all(&state.db)
    .await?;

    if rows.is_empty() {
        return Err(AppError::NotFound(
            "belum ada rilis untuk produk ini".into(),
        ));
    }

    let (kp, public_key_b64) = ensure_product_signing_key(&state.db, &app_id).await?;
    let mut platforms = serde_json::Map::new();
    let mut top_version = String::new();
    let mut top_notes: Option<String> = None;
    let mut top_pub_date = String::new();

    for (idx, r) in rows.into_iter().enumerate() {
        let platform: String = r.get("platform");
        let version: String = r.get("version");
        let url: String = r.get("artifact_url");
        let sha256: Option<String> = r.get("sha256");
        let notes: Option<String> = r.get("notes");
        let created_at: DateTime<Utc> = r.get("created_at");

        if idx == 0 || compare_semver(&version, &top_version) == std::cmp::Ordering::Greater {
            top_version = version.clone();
            top_notes = notes.clone();
            top_pub_date = created_at.to_rfc3339();
        }

        let sign_msg = format!("{app_id}:{platform}:{version}:{url}");
        let sig_b64 = B64_URL.encode(kp.signing_key().sign(sign_msg.as_bytes()).to_bytes());
        platforms.insert(
            platform,
            json!({
                "url": url,
                "signature": sig_b64,
                "sha256": sha256,
                "version": version,
            }),
        );
    }

    Ok(Json(json!({
        "version": top_version,
        "notes": top_notes,
        "pub_date": top_pub_date,
        "publicKeyB64": public_key_b64,
        "platforms": platforms,
    })))
}
