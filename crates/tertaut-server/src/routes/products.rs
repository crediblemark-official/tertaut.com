use axum::{
    Json,
    extract::{Path, Query, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::{CurrentSession, OptionalSession};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    services::{
        billing_connectors::constant_time_eq,
        licensing::{
            CreateProductRequest, IssueLicenseRequest, UpdateLicenseRequest, UpdateProductRequest,
            create_product, delete_license_activation, delete_product, issue_license,
            list_license_activations, list_licenses_for_builder, list_products_for_builder,
            revoke_license, rotate_product_api_key, rotate_product_signing_key, update_license,
            update_product,
        },
        migrator::{
            ImportLicensesRequest, PullMigrateRequest, import_legacy_licenses,
            pull_and_import_legacy_licenses,
        },
        outbound_webhooks::dispatch_outbound_event,
    },
    state::AppState,
};

pub async fn resolve_builder_id_from_user(
    db: &PgPool,
    uid: &str,
    email: Option<&str>,
) -> Result<Uuid, AppError> {
    let clean_uid = uid.trim();
    if clean_uid.is_empty() {
        return Err(AppError::Unauthorized("sesi pengguna tidak valid".into()));
    }
    let existing: Option<Uuid> = sqlx::query_scalar(
        r#"
        SELECT id FROM builders
        WHERE user_id = $1
           OR ($2::TEXT IS NOT NULL AND LOWER(email) = LOWER($2))
        ORDER BY CASE WHEN user_id = $1 THEN 0 ELSE 1 END, created_at ASC
        LIMIT 1
        "#,
    )
    .bind(clean_uid)
    .bind(email.map(str::trim).filter(|s| !s.is_empty()))
    .fetch_optional(db)
    .await?;

    if let Some(id) = existing {
        return Ok(id);
    }

    Ok(Uuid::parse_str(clean_uid)
        .unwrap_or_else(|_| Uuid::new_v5(&Uuid::NAMESPACE_OID, clean_uid.as_bytes())))
}

pub async fn resolve_builder_id(
    db: &PgPool,
    session: &CurrentSession<AppAuthSchema>,
) -> Result<Uuid, AppError> {
    let uid = session
        .user
        .id
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("sesi pengguna tidak valid".into()))?;
    let email = session.user.email.typed().ok().and_then(|o| o.clone());
    resolve_builder_id_from_user(db, uid, email.as_deref()).await
}

pub async fn assert_product_owner(
    db: &PgPool,
    builder_id: Uuid,
    app_id: &str,
) -> Result<(), AppError> {
    let owner: Option<Uuid> =
        sqlx::query_scalar("SELECT builder_id FROM projects WHERE id = $1 LIMIT 1")
            .bind(app_id.trim())
            .fetch_optional(db)
            .await?;

    match owner {
        Some(bid) if bid == builder_id => Ok(()),
        Some(_) => Err(AppError::Forbidden(
            "anda tidak memiliki akses ke produk ini".into(),
        )),
        None => Err(AppError::NotFound(format!("produk '{app_id}' tidak ditemukan"))),
    }
}

pub async fn assert_license_owner(
    db: &PgPool,
    builder_id: Uuid,
    license_id: &str,
) -> Result<String, AppError> {
    let row: Option<(String, Uuid)> = sqlx::query_as(
        "SELECT l.app_id, p.builder_id FROM licenses l JOIN projects p ON p.id = l.app_id WHERE l.id = $1 LIMIT 1",
    )
    .bind(license_id.trim())
    .fetch_optional(db)
    .await?;

    match row {
        Some((app_id, bid)) if bid == builder_id => Ok(app_id),
        Some(_) => Err(AppError::Forbidden(
            "anda tidak memiliki akses ke lisensi ini".into(),
        )),
        None => Err(AppError::NotFound("lisensi tidak ditemukan".into())),
    }
}

pub async fn handle_list_products(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let products = list_products_for_builder(&state.db, builder_id).await?;
    Ok(Json(json!({ "products": products })))
}

pub async fn handle_create_product(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(mut req): Json<CreateProductRequest>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    req.builder_id = Some(builder_id);
    if req.user_id.is_none() {
        req.user_id = session.user.id.as_str().map(str::to_string);
    }
    if req.builder_email.is_none() {
        req.builder_email = session.user.email.typed().ok().and_then(|o| o.clone());
    }
    if req.builder_name.is_none() {
        req.builder_name = session.user.name.typed().ok().and_then(|o| o.clone());
    }
    let product = create_product(&state.db, req).await?;
    Ok(Json(product))
}

pub async fn handle_update_product(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Json(req): Json<UpdateProductRequest>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
    let updated = update_product(&state.db, &app_id, req).await?;
    Ok(Json(updated))
}

pub async fn handle_delete_product(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
    delete_product(&state.db, &app_id).await?;
    Ok(Json(json!({ "deleted": true, "appId": app_id })))
}

pub async fn handle_rotate_signing_key(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
    let (key_version, public_key_b64) = rotate_product_signing_key(&state.db, &app_id).await?;
    Ok(Json(json!({
        "appId": app_id,
        "keyVersion": key_version,
        "publicKeyB64": public_key_b64,
    })))
}

pub async fn handle_rotate_api_key(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
    let (api_key, api_key_preview) = rotate_product_api_key(&state.db, builder_id, &app_id).await?;
    Ok(Json(json!({
        "appId": app_id,
        "apiKey": api_key,
        "apiKeyPreview": api_key_preview,
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseListQuery {
    app_id: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

pub async fn handle_list_licenses(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<LicenseListQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
    }
    let licenses = list_licenses_for_builder(
        &state.db,
        builder_id,
        q.app_id.as_deref().filter(|s| !s.trim().is_empty()),
        q.limit.unwrap_or(100),
        q.offset.unwrap_or(0),
    )
    .await?;
    Ok(Json(json!({ "licenses": licenses })))
}

pub async fn handle_issue_license(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<IssueLicenseRequest>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    let app_id = req.app_id.clone();
    let license = issue_license(&state.db, req).await?;
    dispatch_outbound_event(
        state.db.clone(),
        state.http.clone(),
        app_id,
        "license.issued".into(),
        license.clone(),
    );
    Ok(Json(license))
}

#[derive(Deserialize)]
pub struct S2sIssueLicenseRequest {
    #[serde(alias = "appId")]
    app_id: String,
    #[serde(alias = "customerEmail")]
    customer_email: String,
    #[serde(alias = "licenseType")]
    model: Option<String>,
    #[serde(alias = "maxSeats")]
    max_devices: Option<i32>,
}

pub async fn handle_issue_license_s2s(
    session: OptionalSession<AppAuthSchema>,
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<S2sIssueLicenseRequest>,
) -> Result<Json<Value>, AppError> {
    let bearer_token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if let Some(sess) = session.0 {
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
    } else if let Some(tok) = bearer_token {
        let project_key: Option<String> =
            sqlx::query_scalar("SELECT api_key FROM projects WHERE id = $1 LIMIT 1")
                .bind(req.app_id.trim())
                .fetch_optional(&state.db)
                .await?;

        let matches_project = project_key
            .as_deref()
            .map(|k| constant_time_eq(k.as_bytes(), tok.as_bytes()))
            .unwrap_or(false);
        let matches_global = state
            .config
            .server_api_key
            .as_deref()
            .map(|k| constant_time_eq(k.as_bytes(), tok.as_bytes()))
            .unwrap_or(false);

        if !matches_project && !matches_global {
            return Err(AppError::Unauthorized(
                "API key produk atau TERTAUT_API_KEY tidak valid".into(),
            ));
        }
    } else {
        return Err(AppError::Unauthorized(
            "valid session or project API key bearer token required".into(),
        ));
    }

    let app_id = req.app_id.clone();
    let license = issue_license(
        &state.db,
        IssueLicenseRequest {
            app_id: req.app_id,
            customer_email: req.customer_email,
            license_type: req.model,
            max_seats: req.max_devices,
            features: None,
            domain_binding: None,
            expires_in_days: None,
            maintenance_days: None,
            grace_period_days: None,
        },
    )
    .await?;

    dispatch_outbound_event(
        state.db.clone(),
        state.http.clone(),
        app_id,
        "license.issued".into(),
        license.clone(),
    );

    Ok(Json(license))
}

pub async fn handle_update_license(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(license_id): Path<String>,
    Json(req): Json<UpdateLicenseRequest>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_license_owner(&state.db, builder_id, &license_id).await?;
    let updated = update_license(&state.db, &license_id, req).await?;
    Ok(Json(updated))
}

pub async fn handle_revoke_license(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(license_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_license_owner(&state.db, builder_id, &license_id).await?;
    let app_id = revoke_license(&state.db, &license_id).await?;
    dispatch_outbound_event(
        state.db.clone(),
        state.http.clone(),
        app_id,
        "license.revoked".into(),
        json!({ "licenseId": license_id }),
    );
    Ok(Json(json!({ "revoked": true, "licenseId": license_id })))
}

pub async fn handle_list_license_activations(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(license_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_license_owner(&state.db, builder_id, &license_id).await?;
    let activations = list_license_activations(&state.db, &license_id).await?;
    Ok(Json(json!({ "activations": activations })))
}

pub async fn handle_delete_license_activation(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path((license_id, activation_id)): Path<(String, String)>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_license_owner(&state.db, builder_id, &license_id).await?;
    delete_license_activation(&state.db, &license_id, &activation_id).await?;
    Ok(Json(json!({ "deleted": true, "activationId": activation_id })))
}

pub async fn handle_migrator_import(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<ImportLicensesRequest>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    let result = import_legacy_licenses(&state.db, req).await?;
    Ok(Json(serde_json::to_value(result).map_err(anyhow::Error::from)?))
}

pub async fn handle_migrator_pull(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<PullMigrateRequest>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    let result = pull_and_import_legacy_licenses(&state.db, &state.http, req).await?;
    Ok(Json(serde_json::to_value(result).map_err(anyhow::Error::from)?))
}
