use axum::{
    Json,
    extract::{Path, State},
    http::HeaderMap,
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
    routes::products::{
        resolve_builder_id, resolve_builder_id_from_user, resolve_workspace_access,
    },
    state::AppState,
};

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
        return Err(AppError::Unauthorized(
            "SCIM bearer token tidak valid".into(),
        ));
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

    Err(AppError::Unauthorized(
        "SCIM Bearer token atau sesi dashboard diperlukan".into(),
    ))
}

pub(crate) async fn sync_scim_user_to_auth(
    db: &PgPool,
    email: &str,
    display_name: &str,
    active: bool,
) -> Result<String, AppError> {
    let existing_id: Option<String> =
        sqlx::query_scalar(r#"SELECT id FROM "user" WHERE LOWER(email) = $1 LIMIT 1"#)
            .bind(email)
            .fetch_optional(db)
            .await?;

    let user_id = if let Some(uid) = existing_id {
        let _ = sqlx::query(r#"UPDATE "user" SET name = $2, updated_at = NOW() WHERE id = $1"#)
            .bind(&uid)
            .bind(display_name)
            .execute(db)
            .await;
        uid
    } else {
        let uid = Uuid::now_v7().to_string();
        sqlx::query(
            r#"
            INSERT INTO "user" (id, name, email, email_verified, created_at, updated_at)
            VALUES ($1, $2, $3, TRUE, NOW(), NOW())
            "#,
        )
        .bind(&uid)
        .bind(display_name)
        .bind(email)
        .execute(db)
        .await?;
        uid
    };

    if !active {
        let _ = sqlx::query(
            r#"UPDATE "session" SET active = FALSE, updated_at = NOW() WHERE user_id = $1"#,
        )
        .bind(&user_id)
        .execute(db)
        .await;
    }

    Ok(user_id)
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
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_team() {
        return Err(AppError::Forbidden(
            "pengaturan token SCIM hanya diizinkan untuk owner atau admin".into(),
        ));
    }
    let builder_id = access.builder_id;
    let id = Uuid::now_v7();
    let raw_token = format!(
        "scim_{}{}",
        Uuid::new_v4().simple(),
        Uuid::new_v4().simple()
    );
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
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_team() {
        return Err(AppError::Forbidden(
            "penghapusan token SCIM hanya diizinkan untuk owner atau admin".into(),
        ));
    }
    let builder_id = access.builder_id;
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

    let _ = sync_scim_user_to_auth(&state.db, &email, &name, active).await;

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

    let user_name: String = row.get("user_name");
    let display_name: String = row.get("display_name");
    let is_active: bool = row.get("active");
    let _ = sync_scim_user_to_auth(&state.db, &user_name, &display_name, is_active).await;

    Ok(Json(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "id": row.get::<String, _>("id"),
        "userName": user_name,
        "displayName": display_name,
        "active": is_active,
    })))
}

pub async fn handle_scim_delete_user(
    session: OptionalSession<AppAuthSchema>,
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(scim_user_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_scim_builder(&state.db, &session, &headers).await?;
    let email: Option<String> = sqlx::query_scalar(
        "DELETE FROM scim_directory_users WHERE id = $1 AND builder_id = $2 RETURNING user_name",
    )
    .bind(&scim_user_id)
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?;
    let Some(deleted_email) = email else {
        return Err(AppError::NotFound("SCIM user tidak ditemukan".into()));
    };
    let _ = sync_scim_user_to_auth(&state.db, &deleted_email, &deleted_email, false).await;
    Ok(Json(json!({ "deleted": true, "id": scim_user_id })))
}
