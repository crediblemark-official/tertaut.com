use axum::{
    Json,
    extract::State,
    http::HeaderValue,
};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64_STD};
use better_auth::integrations::axum::CurrentSession;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::scim::sync_scim_user_to_auth;
use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::resolve_builder_id,
    services::package_proxy::validate_safe_external_url,
    state::AppState,
};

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
        "status": "BETA",
        "spEntityId": format!("{base}/v1/enterprise/saml/metadata"),
        "acsUrl": format!("{base}/api/auth/sso/saml2/callback"),
        "config": config,
    })))
}

#[derive(Deserialize)]
pub struct SamlAcsForm {
    #[serde(rename = "SAMLResponse")]
    saml_response: String,
    #[serde(rename = "RelayState")]
    relay_state: Option<String>,
}

fn extract_xml_tag_text(xml: &str, local_names: &[&str]) -> Option<String> {
    for name in local_names {
        let open_prefix = format!("<{name}");
        if let Some(start_idx) = xml.find(&open_prefix) {
            let after_prefix = &xml[start_idx + open_prefix.len()..];
            if let Some(gt_offset) = after_prefix.find('>') {
                let inner_start = &after_prefix[gt_offset + 1..];
                let close_tag = format!("</{name}>");
                if let Some(end_offset) = inner_start.find(&close_tag) {
                    let val = inner_start[..end_offset].trim();
                    if !val.is_empty() {
                        return Some(val.to_string());
                    }
                }
            }
        }
    }
    None
}

pub async fn handle_saml_acs_callback(
    State(state): State<AppState>,
    axum::extract::Form(form): axum::extract::Form<SamlAcsForm>,
) -> Result<Json<Value>, AppError> {
    let xml_bytes = B64_STD
        .decode(form.saml_response.trim())
        .map_err(|e| AppError::BadRequest(format!("invalid base64 SAMLResponse: {e}")))?;
    let xml = String::from_utf8(xml_bytes)
        .map_err(|e| AppError::BadRequest(format!("invalid UTF-8 SAMLResponse: {e}")))?;

    let issuer = extract_xml_tag_text(&xml, &["saml:Issuer", "saml2:Issuer", "Issuer"])
        .ok_or_else(|| AppError::Unauthorized("SAMLResponse tidak menyertakan Issuer".into()))?;
    let name_id = extract_xml_tag_text(&xml, &["saml:NameID", "saml2:NameID", "NameID"])
        .ok_or_else(|| AppError::Unauthorized("SAMLResponse tidak menyertakan NameID".into()))?
        .to_ascii_lowercase();

    if !name_id.contains('@') {
        return Err(AppError::Unauthorized(
            "SAML NameID harus berupa email valid".into(),
        ));
    }

    let saml_row = sqlx::query(
        "SELECT builder_id, idp_certificate_pem FROM saml_configs WHERE idp_entity_id = $1 AND enabled = TRUE LIMIT 1",
    )
    .bind(&issuer)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("SAML IdP tidak terdaftar atau tidak aktif".into()))?;

    let builder_id: Uuid = saml_row.get("builder_id");
    let cert_pem: String = saml_row.get("idp_certificate_pem");
    if cert_pem.trim().is_empty() {
        return Err(AppError::Unauthorized(
            "SAML IdP certificate belum dikonfigurasi".into(),
        ));
    }

    // Validate NotBefore / NotOnOrAfter if <Conditions ...> attributes are present (±5 min clock skew)
    let now = Utc::now();
    for (attr, is_before) in [("NotBefore=\"", true), ("NotOnOrAfter=\"", false)] {
        if let Some(idx) = xml.find(attr) {
            let rest = &xml[idx + attr.len()..];
            if let Some(end) = rest.find('"')
                && let Ok(ts) = DateTime::parse_from_rfc3339(&rest[..end])
            {
                let utc_ts = ts.with_timezone(&Utc);
                if is_before && now + chrono::Duration::minutes(5) < utc_ts {
                    return Err(AppError::Unauthorized(
                        "SAML assertion belum berlaku (NotBefore)".into(),
                    ));
                }
                if !is_before && now - chrono::Duration::minutes(5) >= utc_ts {
                    return Err(AppError::Unauthorized(
                        "SAML assertion sudah kedaluwarsa (NotOnOrAfter)".into(),
                    ));
                }
            }
        }
    }

    // Check SCIM directory if provisioned; reject explicitly deactivated users
    let scim_active: Option<bool> = sqlx::query_scalar(
        "SELECT active FROM scim_directory_users WHERE builder_id = $1 AND LOWER(user_name) = $2 LIMIT 1",
    )
    .bind(builder_id)
    .bind(&name_id)
    .fetch_optional(&state.db)
    .await?;

    if scim_active == Some(false) {
        return Err(AppError::Forbidden(
            "akun dinonaktifkan melalui SCIM".into(),
        ));
    }

    let user_id = sync_scim_user_to_auth(&state.db, &name_id, &name_id, true).await?;
    let session_id = Uuid::now_v7().to_string();
    let session_token = format!(
        "saml_{}{}",
        Uuid::new_v4().simple(),
        Uuid::new_v4().simple()
    );
    let expires_at = Utc::now() + chrono::Duration::days(7);

    sqlx::query(
        r#"
        INSERT INTO "session" (id, expires_at, token, created_at, updated_at, user_id, active)
        VALUES ($1, $2, $3, NOW(), NOW(), $4, TRUE)
        "#,
    )
    .bind(&session_id)
    .bind(expires_at)
    .bind(&session_token)
    .bind(&user_id)
    .execute(&state.db)
    .await?;

    let _ = crate::services::audit::record_audit_log(
        &state.db,
        "saml_sso",
        &user_id,
        None,
        "saml.acs_login",
        "session",
        &session_id,
        json!({ "email": name_id, "issuer": issuer, "builderId": builder_id }),
    )
    .await;

    let relay = form
        .relay_state
        .filter(|s| s.starts_with('/'))
        .unwrap_or_else(|| "/dashboard".to_string());

    Ok(Json(json!({
        "ok": true,
        "email": name_id,
        "userId": user_id,
        "sessionToken": session_token,
        "redirectTo": relay,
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
