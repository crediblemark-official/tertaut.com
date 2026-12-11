use axum::{
    Json,
    extract::{Path, Query, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::{CurrentSession, OptionalSession};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;

use super::ownership::{
    assert_license_owner, assert_product_owner, resolve_builder_id, resolve_builder_id_from_user,
    resolve_workspace_access,
};
use crate::{
    auth::AppAuthSchema,
    error::AppError,
    services::{
        billing_connectors::constant_time_eq,
        licensing::{
            IssueLicenseRequest, UpdateLicenseRequest, delete_license_activation, issue_license,
            list_license_activations, list_licenses_for_builder, revoke_license, update_license,
        },
        outbound_webhooks::dispatch_outbound_event,
    },
    state::AppState,
};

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
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "penerbitan lisensi memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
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

    let mut is_test_key = false;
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
        let row = sqlx::query("SELECT api_key, test_api_key FROM projects WHERE id = $1 LIMIT 1")
            .bind(req.app_id.trim())
            .fetch_optional(&state.db)
            .await?;

        let matches_live = row
            .as_ref()
            .map(|r| {
                let k: String = r.get("api_key");
                !k.is_empty() && constant_time_eq(k.as_bytes(), tok.as_bytes())
            })
            .unwrap_or(false);
        let matches_test = row
            .as_ref()
            .map(|r| {
                let k: String = r.get("test_api_key");
                !k.is_empty() && constant_time_eq(k.as_bytes(), tok.as_bytes())
            })
            .unwrap_or(false);
        let matches_global = state
            .config
            .server_api_key
            .as_deref()
            .map(|k| constant_time_eq(k.as_bytes(), tok.as_bytes()))
            .unwrap_or(false);

        if !matches_live && !matches_test && !matches_global {
            return Err(AppError::Unauthorized(
                "API key produk atau TERTAUT_API_KEY tidak valid".into(),
            ));
        }
        is_test_key = matches_test;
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
            mode: Some(if is_test_key {
                "test".into()
            } else {
                "live".into()
            }),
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
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pembaruan lisensi memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
    assert_license_owner(&state.db, builder_id, &license_id).await?;
    let updated = update_license(&state.db, &license_id, req).await?;
    Ok(Json(updated))
}

pub async fn handle_revoke_license(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(license_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pencabutan lisensi memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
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
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_dev() {
        return Err(AppError::Forbidden(
            "pelepasan perangkat memerlukan peran owner, admin, atau developer".into(),
        ));
    }
    let builder_id = access.builder_id;
    assert_license_owner(&state.db, builder_id, &license_id).await?;
    delete_license_activation(&state.db, &license_id, &activation_id).await?;
    Ok(Json(
        json!({ "deleted": true, "activationId": activation_id }),
    ))
}
