use axum::{
    Json,
    extract::{Path, Query, State},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};

use super::ownership::{
    ProductAuth, assert_product_owner, resolve_builder_id, resolve_workspace_access,
};
use crate::{
    auth::AppAuthSchema,
    error::AppError,
    services::{
        licensing::{
            CreateProductRequest, UpdateProductRequest, create_product, delete_product,
            list_products_for_builder, rotate_product_api_key, rotate_product_signing_key,
            update_product,
        },
        migrator::{
            ImportLicensesRequest, PullMigrateRequest, import_legacy_licenses,
            pull_and_import_legacy_licenses,
        },
    },
    state::AppState,
};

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
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pembuatan produk memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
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
    auth: ProductAuth,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Json(req): Json<UpdateProductRequest>,
) -> Result<Json<Value>, AppError> {
    let ctx = auth.authorize_product(&state.db, &app_id).await?;
    if !ctx.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pembaruan produk memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let updated = update_product(&state.db, &app_id, req).await?;
    Ok(Json(updated))
}

pub async fn handle_delete_product(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_team() {
        return Err(AppError::Forbidden(
            "penghapusan produk hanya diizinkan untuk owner atau admin".into(),
        ));
    }
    let builder_id = access.builder_id;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
    delete_product(&state.db, &app_id).await?;
    Ok(Json(json!({ "deleted": true, "appId": app_id })))
}

pub async fn handle_rotate_signing_key(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "rotasi kunci memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
    let (key_version, public_key_b64) = rotate_product_signing_key(&state.db, &app_id).await?;
    Ok(Json(json!({
        "appId": app_id,
        "keyVersion": key_version,
        "publicKeyB64": public_key_b64,
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RotateApiKeyQuery {
    mode: Option<String>,
}

pub async fn handle_rotate_api_key(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(app_id): Path<String>,
    Query(q): Query<RotateApiKeyQuery>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "rotasi API key memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
    assert_product_owner(&state.db, builder_id, &app_id).await?;
    let mode = q
        .mode
        .as_deref()
        .filter(|m| m.eq_ignore_ascii_case("test"))
        .unwrap_or("live");
    let (api_key, api_key_preview) =
        rotate_product_api_key(&state.db, builder_id, &app_id, mode).await?;
    Ok(Json(json!({
        "appId": app_id,
        "mode": mode,
        "apiKey": api_key,
        "apiKeyPreview": api_key_preview,
    })))
}

pub async fn handle_migrator_import(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<ImportLicensesRequest>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "impor lisensi memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    let result = import_legacy_licenses(&state.db, req).await?;
    Ok(Json(
        serde_json::to_value(result).map_err(anyhow::Error::from)?,
    ))
}

pub async fn handle_migrator_pull(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<PullMigrateRequest>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "impor lisensi memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;
    let result = pull_and_import_legacy_licenses(&state.db, &state.http, req).await?;
    Ok(Json(
        serde_json::to_value(result).map_err(anyhow::Error::from)?,
    ))
}
