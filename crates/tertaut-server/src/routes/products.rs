use axum::{
    Json,
    extract::{Path, Query, State},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    services::{
        licensing::{
            CreateProductRequest, IssueLicenseRequest, create_product, issue_license,
            list_licenses, list_products, revoke_license,
        },
        migrator::{
            ImportLicensesRequest, PullMigrateRequest, import_legacy_licenses,
            pull_and_import_legacy_licenses,
        },
    },
    state::AppState,
};

pub fn builder_uuid_from_session(session: &CurrentSession<AppAuthSchema>) -> Uuid {
    let uid = session.user.id.as_str().unwrap_or("anonymous");
    Uuid::parse_str(uid).unwrap_or_else(|_| Uuid::new_v5(&Uuid::NAMESPACE_OID, uid.as_bytes()))
}

pub async fn handle_list_products(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let products = list_products(&state.db).await?;
    Ok(Json(json!({ "products": products })))
}

pub async fn handle_create_product(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(mut req): Json<CreateProductRequest>,
) -> Result<Json<Value>, AppError> {
    req.builder_id = Some(builder_uuid_from_session(&session));
    let product = create_product(&state.db, req).await?;
    Ok(Json(product))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseListQuery {
    app_id: Option<String>,
}

pub async fn handle_list_licenses(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<LicenseListQuery>,
) -> Result<Json<Value>, AppError> {
    let licenses = list_licenses(&state.db, q.app_id.as_deref()).await?;
    Ok(Json(json!({ "licenses": licenses })))
}

pub async fn handle_issue_license(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<IssueLicenseRequest>,
) -> Result<Json<Value>, AppError> {
    let license = issue_license(&state.db, req).await?;
    Ok(Json(license))
}

pub async fn handle_revoke_license(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(license_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    revoke_license(&state.db, &license_id).await?;
    Ok(Json(json!({ "revoked": true, "licenseId": license_id })))
}

pub async fn handle_migrator_import(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<ImportLicensesRequest>,
) -> Result<Json<Value>, AppError> {
    let result = import_legacy_licenses(&state.db, req).await?;
    Ok(Json(serde_json::to_value(result).map_err(anyhow::Error::from)?))
}

pub async fn handle_migrator_pull(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<PullMigrateRequest>,
) -> Result<Json<Value>, AppError> {
    let result = pull_and_import_legacy_licenses(&state.db, &state.http, req).await?;
    Ok(Json(serde_json::to_value(result).map_err(anyhow::Error::from)?))
}
