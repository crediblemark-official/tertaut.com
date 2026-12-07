use axum::{
    Json,
    extract::{Path, Query, State},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::builder_uuid_from_session,
    services::{
        audit::list_audit_logs,
        licensing::{IssueLicenseRequest, issue_license},
        tier_guard::{PlanTier, enforce_feature_tier},
    },
    state::AppState,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateResellerReq {
    name: String,
    contact_email: String,
    tier_level: Option<i32>,
    allocated_seats: i32,
    plan_tier: Option<String>,
}

pub async fn handle_list_resellers(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = builder_uuid_from_session(&session);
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
    let builder_id = builder_uuid_from_session(&session);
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
}

pub async fn handle_audit_logs(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<AuditQuery>,
) -> Result<Json<Value>, AppError> {
    let logs = list_audit_logs(&state.db, q.app_id.as_deref(), q.limit.unwrap_or(50)).await?;
    Ok(Json(json!({ "logs": logs })))
}

pub async fn handle_saml_metadata(State(state): State<AppState>) -> axum::response::Response {
    let base = state.config.better_auth_url.trim_end_matches('/');
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<md:EntityDescriptor xmlns:md="urn:oasis:names:tc:SAML:2.0:metadata" entityID="{base}/v1/enterprise/saml/metadata">
  <md:SPSSODescriptor protocolSupportEnumeration="urn:oasis:names:tc:SAML:2.0:protocol">
    <md:AssertionConsumerService Binding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-POST" Location="{base}/api/auth/sso/saml2/callback" index="1"/>
  </md:SPSSODescriptor>
</md:EntityDescriptor>"#
    );
    axum::response::Response::builder()
        .header("content-type", "application/samlmetadata+xml")
        .body(axum::body::Body::from(xml))
        .unwrap()
}

pub async fn handle_scim_list_users(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let rows = sqlx::query(r#"SELECT id, email, name FROM "user" ORDER BY created_at DESC LIMIT 100"#)
        .fetch_all(&state.db)
        .await?;

    let resources: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
                "id": r.get::<String, _>("id"),
                "userName": r.get::<Option<String>, _>("email"),
                "displayName": r.get::<Option<String>, _>("name"),
                "active": true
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
}

pub async fn handle_scim_create_user(
    _session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<ScimCreateUserReq>,
) -> Result<Json<Value>, AppError> {
    let id = Uuid::new_v4().to_string();
    let email = req.user_name.trim().to_ascii_lowercase();
    let name = req.display_name.unwrap_or_else(|| email.clone());

    sqlx::query(
        r#"INSERT INTO "user" (id, name, email, email_verified, created_at, updated_at) VALUES ($1, $2, $3, TRUE, NOW(), NOW()) ON CONFLICT (id) DO NOTHING"#,
    )
    .bind(&id)
    .bind(&name)
    .bind(&email)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "schemas": ["urn:ietf:params:scim:schemas:core:2.0:User"],
        "id": id,
        "userName": email,
        "displayName": name,
        "active": true
    })))
}
