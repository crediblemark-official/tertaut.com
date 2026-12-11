use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64_STD};
use better_auth::__private_core::utils::cookie_utils::create_session_cookie;
use better_auth::integrations::axum::CurrentSession;
use chrono::{DateTime, Utc};
use openssl::x509::X509;
use roxmltree::Document;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::scim::sync_scim_user_to_auth;
use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{resolve_builder_id, resolve_workspace_access},
    services::{
        package_proxy::validate_safe_external_url,
        saml_sso::{parse_and_extract_saml_metadata, verify_saml_assertion},
    },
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
    allowed_domains: Option<Vec<String>>,
}

pub async fn handle_get_saml_config(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let row = sqlx::query(
        "SELECT idp_entity_id, idp_sso_url, idp_certificate_pem, enabled, allowed_domains, updated_at FROM saml_configs WHERE builder_id = $1 LIMIT 1",
    )
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?;

    let base = state.config.better_auth_url.trim_end_matches('/');
    let mut ready = false;
    let config = row.map(|r| {
        let idp_entity: String = r.get("idp_entity_id");
        let idp_sso: String = r.get("idp_sso_url");
        let idp_cert: String = r.get("idp_certificate_pem");
        let enabled: bool = r.get("enabled");
        let domains: Vec<String> = r.get("allowed_domains");
        ready = enabled && !idp_sso.trim().is_empty() && !idp_cert.trim().is_empty();
        json!({
            "idpEntityId": idp_entity,
            "idpSsoUrl": idp_sso,
            "idpCertificatePem": idp_cert,
            "enabled": enabled,
            "allowedDomains": domains,
            "updatedAt": r.get::<DateTime<Utc>, _>("updated_at"),
        })
    });
    let status = if ready {
        "ACTIVE"
    } else if config.is_some() {
        "DRAFT"
    } else {
        "UNCONFIGURED"
    };

    Ok(Json(json!({
        "status": status,
        "spEntityId": format!("{base}/v1/enterprise/saml/metadata"),
        "acsUrl": format!("{base}/api/auth/sso/saml2/callback"),
        "loginUrl": format!("{base}/v1/enterprise/saml/login"),
        "config": config,
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SamlLoginQuery {
    email: Option<String>,
    domain: Option<String>,
    redirect: Option<String>,
    format: Option<String>,
}

fn escape_html_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub async fn handle_saml_login(
    State(state): State<AppState>,
    Query(q): Query<SamlLoginQuery>,
) -> Result<Response, AppError> {
    let domain = q
        .domain
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_ascii_lowercase)
        .or_else(|| {
            q.email.as_deref().and_then(|e| {
                e.trim()
                    .split_once('@')
                    .map(|(_, d)| d.to_ascii_lowercase())
            })
        })
        .map(|d| d.trim_start_matches('@').to_string())
        .filter(|d| !d.is_empty())
        .ok_or_else(|| AppError::BadRequest("email atau domain perusahaan wajib diisi".into()))?;

    let row = sqlx::query(
        r#"
        SELECT idp_sso_url
        FROM saml_configs
        WHERE enabled = TRUE
          AND idp_sso_url <> ''
          AND $1 = ANY(allowed_domains)
        ORDER BY updated_at DESC
        LIMIT 1
        "#,
    )
    .bind(&domain)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| {
        AppError::NotFound(format!(
            "konfigurasi SAML SSO aktif untuk domain '{domain}' belum tersedia"
        ))
    })?;

    let idp_sso_url: String = row.get("idp_sso_url");
    let base = state.config.better_auth_url.trim_end_matches('/');
    let req_id = format!("_tt_{}", Uuid::new_v4().simple());
    let issue_instant = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let sp_entity_id = format!("{base}/v1/enterprise/saml/metadata");
    let acs_url = format!("{base}/api/auth/sso/saml2/callback");

    let authn_xml = format!(
        r#"<samlp:AuthnRequest xmlns:samlp="urn:oasis:names:tc:SAML:2.0:protocol" xmlns:saml="urn:oasis:names:tc:SAML:2.0:assertion" ID="{req_id}" Version="2.0" IssueInstant="{issue_instant}" Destination="{}" AssertionConsumerServiceURL="{acs_url}" ProtocolBinding="urn:oasis:names:tc:SAML:2.0:bindings:HTTP-POST"><saml:Issuer>{sp_entity_id}</saml:Issuer><samlp:NameIDPolicy Format="urn:oasis:names:tc:SAML:1.1:nameid-format:emailAddress" AllowCreate="true"/></samlp:AuthnRequest>"#,
        escape_html_attr(&idp_sso_url)
    );
    let saml_request = B64_STD.encode(authn_xml.as_bytes());
    let relay_state = q
        .redirect
        .as_deref()
        .map(str::trim)
        .filter(|s| {
            s.starts_with('/') && !s.starts_with("//") && !s.contains('\r') && !s.contains('\n')
        })
        .unwrap_or("/dashboard")
        .to_string();

    if q.format.as_deref() == Some("json") {
        return Ok(Json(json!({
            "mode": "post",
            "idpSsoUrl": idp_sso_url,
            "samlRequest": saml_request,
            "relayState": relay_state,
        }))
        .into_response());
    }

    let html = format!(
        r#"<!doctype html><html><body style="font-family:sans-serif;padding:2rem"><p>Mengarahkan ke penyedia identitas SSO...</p><form id="saml-form" method="POST" action="{}"><input type="hidden" name="SAMLRequest" value="{saml_request}"/><input type="hidden" name="RelayState" value="{}"/><noscript><button type="submit">Lanjutkan ke SSO</button></noscript></form><script>document.getElementById('saml-form').submit();</script></body></html>"#,
        escape_html_attr(&idp_sso_url),
        escape_html_attr(&relay_state)
    );
    Ok(Html(html).into_response())
}

#[derive(Deserialize)]
pub struct SamlAcsForm {
    #[serde(rename = "SAMLResponse")]
    saml_response: String,
    #[serde(rename = "RelayState")]
    relay_state: Option<String>,
}

pub async fn handle_saml_acs_callback(
    State(state): State<AppState>,
    axum::extract::Form(form): axum::extract::Form<SamlAcsForm>,
) -> Result<Response, AppError> {
    let xml_bytes = B64_STD
        .decode(form.saml_response.trim())
        .map_err(|e| AppError::BadRequest(format!("invalid base64 SAMLResponse: {e}")))?;
    let xml = String::from_utf8(xml_bytes)
        .map_err(|e| AppError::BadRequest(format!("invalid UTF-8 SAMLResponse: {e}")))?;

    let doc = Document::parse(&xml)
        .map_err(|e| AppError::BadRequest(format!("invalid XML SAMLResponse: {e}")))?;
    let (root, assertion, issuer) = parse_and_extract_saml_metadata(&doc)?;

    let saml_row = sqlx::query(
        "SELECT builder_id, idp_certificate_pem, allowed_domains FROM saml_configs WHERE idp_entity_id = $1 AND enabled = TRUE LIMIT 1",
    )
    .bind(&issuer)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("SAML IdP tidak terdaftar atau tidak aktif".into()))?;

    let builder_id: Uuid = saml_row.get("builder_id");
    let cert_pem: String = saml_row.get("idp_certificate_pem");
    let allowed_domains: Vec<String> = saml_row.get("allowed_domains");
    if cert_pem.trim().is_empty() {
        return Err(AppError::Unauthorized(
            "SAML IdP certificate belum dikonfigurasi".into(),
        ));
    }

    let base = state.config.better_auth_url.trim_end_matches('/');
    let expected_acs_url = format!("{base}/api/auth/sso/saml2/callback");
    let expected_sp_entity_id = format!("{base}/v1/enterprise/saml/metadata");
    let verified = verify_saml_assertion(
        root,
        assertion,
        issuer,
        &cert_pem,
        &expected_acs_url,
        &expected_sp_entity_id,
    )?;

    let _ = sqlx::query("DELETE FROM saml_assertion_replays WHERE expires_at < NOW()")
        .execute(&state.db)
        .await;

    let replay_inserted: Option<String> = sqlx::query_scalar(
        r#"
        INSERT INTO saml_assertion_replays (assertion_id, issuer, expires_at)
        VALUES ($1, $2, $3)
        ON CONFLICT (issuer, assertion_id) DO NOTHING
        RETURNING assertion_id
        "#,
    )
    .bind(&verified.assertion_id)
    .bind(&verified.issuer)
    .bind(verified.replay_expires_at)
    .fetch_optional(&state.db)
    .await?;

    if replay_inserted.is_none() {
        return Err(AppError::Unauthorized(
            "SAML assertion replay terdeteksi".into(),
        ));
    }

    // Check SCIM directory if provisioned; reject explicitly deactivated users
    let scim_active: Option<bool> = sqlx::query_scalar(
        "SELECT active FROM scim_directory_users WHERE builder_id = $1 AND LOWER(user_name) = $2 LIMIT 1",
    )
    .bind(builder_id)
    .bind(&verified.name_id)
    .fetch_optional(&state.db)
    .await?;

    if scim_active == Some(false) {
        return Err(AppError::Forbidden(
            "akun dinonaktifkan melalui SCIM".into(),
        ));
    }

    // Prevent cross-tenant account takeover: require NameID to be either
    // provisioned in this builder's SCIM directory OR match an allowed domain
    // (explicitly configured or the builder's own email domain), and never
    // belong to a different builder's primary email.
    let other_builder: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM builders WHERE LOWER(email) = LOWER($1) AND id <> $2 LIMIT 1",
    )
    .bind(&verified.name_id)
    .bind(builder_id)
    .fetch_optional(&state.db)
    .await?;
    if other_builder.is_some() {
        return Err(AppError::Forbidden(
            "email SAML terdaftar pada tenant lain".into(),
        ));
    }

    if scim_active != Some(true) {
        let name_domain = verified
            .name_id
            .split('@')
            .nth(1)
            .map(|d| d.trim().to_ascii_lowercase())
            .filter(|d| !d.is_empty())
            .ok_or_else(|| AppError::Unauthorized("SAML NameID harus berupa email valid".into()))?;

        let domain_allowed = if !allowed_domains.is_empty() {
            allowed_domains
                .iter()
                .any(|d| d.trim().eq_ignore_ascii_case(&name_domain))
        } else {
            let builder_email: Option<String> =
                sqlx::query_scalar("SELECT email FROM builders WHERE id = $1 LIMIT 1")
                    .bind(builder_id)
                    .fetch_optional(&state.db)
                    .await?;
            builder_email
                .as_deref()
                .and_then(|e| e.split('@').nth(1))
                .map(|d| d.trim().eq_ignore_ascii_case(&name_domain))
                .unwrap_or(false)
        };

        if !domain_allowed {
            return Err(AppError::Forbidden(
                "domain email SAML tidak diizinkan untuk tenant ini".into(),
            ));
        }
    }

    let user_id =
        sync_scim_user_to_auth(&state.db, &verified.name_id, &verified.name_id, true).await?;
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
        json!({ "email": verified.name_id, "issuer": verified.issuer, "builderId": builder_id }),
    )
    .await;

    let cookie_header = create_session_cookie(&session_token, state.auth.config())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("failed to sign session cookie: {e}")))?;

    let relay = form
        .relay_state
        .filter(|s| {
            s.starts_with('/') && !s.starts_with("//") && !s.contains('\r') && !s.contains('\n')
        })
        .unwrap_or_else(|| "/dashboard".to_string());

    let mut resp = (StatusCode::SEE_OTHER, Redirect::to(&relay)).into_response();
    resp.headers_mut().insert(
        header::SET_COOKIE,
        HeaderValue::from_str(&cookie_header)
            .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Set-Cookie header: {e}")))?,
    );
    Ok(resp)
}

pub async fn handle_upsert_saml_config(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpsertSamlConfigReq>,
) -> Result<Json<Value>, AppError> {
    let access = resolve_workspace_access(&state.db, &session).await?;
    if !access.role.can_manage_team() {
        return Err(AppError::Forbidden(
            "konfigurasi SAML SSO hanya diizinkan untuk owner atau admin".into(),
        ));
    }
    let builder_id = access.builder_id;
    if !req.idp_sso_url.trim().is_empty() {
        let _ = validate_safe_external_url(&req.idp_sso_url).await?;
    }
    let cert_trimmed = req.idp_certificate_pem.trim();
    if !cert_trimmed.is_empty() {
        X509::from_pem(cert_trimmed.as_bytes()).map_err(|_| {
            AppError::BadRequest(
                "idpCertificatePem harus berupa sertifikat X.509 PEM yang valid".into(),
            )
        })?;
    }

    let normalized_domains: Vec<String> = req
        .allowed_domains
        .unwrap_or_default()
        .into_iter()
        .map(|d| d.trim().trim_start_matches('@').to_ascii_lowercase())
        .filter(|d| !d.is_empty())
        .collect();

    sqlx::query(
        r#"
        INSERT INTO saml_configs (builder_id, idp_entity_id, idp_sso_url, idp_certificate_pem, enabled, allowed_domains, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, NOW())
        ON CONFLICT (builder_id) DO UPDATE
        SET idp_entity_id = EXCLUDED.idp_entity_id,
            idp_sso_url = EXCLUDED.idp_sso_url,
            idp_certificate_pem = EXCLUDED.idp_certificate_pem,
            enabled = EXCLUDED.enabled,
            allowed_domains = EXCLUDED.allowed_domains,
            updated_at = NOW()
        "#,
    )
    .bind(builder_id)
    .bind(req.idp_entity_id.trim())
    .bind(req.idp_sso_url.trim())
    .bind(cert_trimmed)
    .bind(req.enabled.unwrap_or(false))
    .bind(&normalized_domains)
    .execute(&state.db)
    .await?;

    Ok(Json(json!({ "saved": true })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::saml_sso::{C14N_EXC, canonicalize_element, digest_for_algorithm};
    use openssl::asn1::Asn1Time;
    use openssl::bn::BigNum;
    use openssl::hash::MessageDigest;
    use openssl::pkey::PKey;
    use openssl::rsa::Rsa;
    use openssl::sign::Signer;
    use openssl::x509::{X509Builder, X509NameBuilder};
    use std::collections::BTreeSet;

    fn generate_test_cert_and_key() -> (String, PKey<openssl::pkey::Private>) {
        let rsa = Rsa::generate(2048).unwrap();
        let pkey = PKey::from_rsa(rsa).unwrap();

        let mut name = X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", "test-idp.example.com")
            .unwrap();
        let name = name.build();

        let mut builder = X509Builder::new().unwrap();
        builder.set_version(2).unwrap();
        let serial = BigNum::from_u32(1).unwrap().to_asn1_integer().unwrap();
        builder.set_serial_number(&serial).unwrap();
        builder.set_subject_name(&name).unwrap();
        builder.set_issuer_name(&name).unwrap();
        builder.set_pubkey(&pkey).unwrap();
        builder
            .set_not_before(&Asn1Time::days_from_now(0).unwrap())
            .unwrap();
        builder
            .set_not_after(&Asn1Time::days_from_now(30).unwrap())
            .unwrap();
        builder.sign(&pkey, MessageDigest::sha256()).unwrap();
        let cert = builder.build();
        let pem = String::from_utf8(cert.to_pem().unwrap()).unwrap();
        (pem, pkey)
    }

    fn build_signed_saml_response(
        pkey: &PKey<openssl::pkey::Private>,
        email: &str,
        not_before: &str,
        not_on_or_after: &str,
    ) -> String {
        let assertion_id = "_assert123";
        let unsigned_assertion = format!(
            r#"<saml:Assertion xmlns:saml="urn:oasis:names:tc:SAML:2.0:assertion" ID="{assertion_id}" IssueInstant="2026-12-08T00:00:00Z" Version="2.0"><saml:Issuer>https://idp.example.com</saml:Issuer><saml:Subject><saml:NameID>{email}</saml:NameID></saml:Subject><saml:Conditions NotBefore="{not_before}" NotOnOrAfter="{not_on_or_after}"><saml:AudienceRestriction><saml:Audience>http://localhost:3000/v1/enterprise/saml/metadata</saml:Audience></saml:AudienceRestriction></saml:Conditions></saml:Assertion>"#
        );
        let doc = Document::parse(&unsigned_assertion).unwrap();
        let canon_assertion =
            canonicalize_element(doc.root_element(), None, C14N_EXC, &BTreeSet::new()).unwrap();
        let digest =
            digest_for_algorithm("http://www.w3.org/2001/04/xmlenc#sha256", &canon_assertion)
                .unwrap();
        let digest_b64 = B64_STD.encode(digest);

        let signed_info_xml = format!(
            r##"<ds:SignedInfo xmlns:ds="http://www.w3.org/2000/09/xmldsig#"><ds:CanonicalizationMethod Algorithm="http://www.w3.org/2001/10/xml-exc-c14n#"></ds:CanonicalizationMethod><ds:SignatureMethod Algorithm="http://www.w3.org/2001/04/xmldsig-more#rsa-sha256"></ds:SignatureMethod><ds:Reference URI="#{assertion_id}"><ds:Transforms><ds:Transform Algorithm="http://www.w3.org/2000/09/xmldsig#enveloped-signature"></ds:Transform><ds:Transform Algorithm="http://www.w3.org/2001/10/xml-exc-c14n#"></ds:Transform></ds:Transforms><ds:DigestMethod Algorithm="http://www.w3.org/2001/04/xmlenc#sha256"></ds:DigestMethod><ds:DigestValue>{digest_b64}</ds:DigestValue></ds:Reference></ds:SignedInfo>"##
        );
        let si_doc = Document::parse(&signed_info_xml).unwrap();
        let canon_si =
            canonicalize_element(si_doc.root_element(), None, C14N_EXC, &BTreeSet::new()).unwrap();

        let mut signer = Signer::new(MessageDigest::sha256(), pkey).unwrap();
        signer.update(&canon_si).unwrap();
        let sig_b64 = B64_STD.encode(signer.sign_to_vec().unwrap());

        format!(
            r#"<samlp:Response xmlns:samlp="urn:oasis:names:tc:SAML:2.0:protocol" ID="_resp123" Destination="http://localhost:3000/api/auth/sso/saml2/callback" Version="2.0"><saml:Issuer xmlns:saml="urn:oasis:names:tc:SAML:2.0:assertion">https://idp.example.com</saml:Issuer><saml:Assertion xmlns:saml="urn:oasis:names:tc:SAML:2.0:assertion" ID="{assertion_id}" IssueInstant="2026-12-08T00:00:00Z" Version="2.0"><saml:Issuer>https://idp.example.com</saml:Issuer><ds:Signature xmlns:ds="http://www.w3.org/2000/09/xmldsig#">{signed_info_xml}<ds:SignatureValue>{sig_b64}</ds:SignatureValue></ds:Signature><saml:Subject><saml:NameID>{email}</saml:NameID></saml:Subject><saml:Conditions NotBefore="{not_before}" NotOnOrAfter="{not_on_or_after}"><saml:AudienceRestriction><saml:Audience>http://localhost:3000/v1/enterprise/saml/metadata</saml:Audience></saml:AudienceRestriction></saml:Conditions></saml:Assertion></samlp:Response>"#
        )
    }

    #[test]
    fn verifies_valid_signed_saml_assertion() {
        let (cert_pem, pkey) = generate_test_cert_and_key();
        let nb = (Utc::now() - chrono::Duration::minutes(1)).to_rfc3339();
        let noa = (Utc::now() + chrono::Duration::minutes(10)).to_rfc3339();
        let xml = build_signed_saml_response(&pkey, "Alice@Example.com", &nb, &noa);
        let doc = Document::parse(&xml).unwrap();
        let (root, assertion, issuer) = parse_and_extract_saml_metadata(&doc).unwrap();
        let verified = verify_saml_assertion(
            root,
            assertion,
            issuer,
            &cert_pem,
            "http://localhost:3000/api/auth/sso/saml2/callback",
            "http://localhost:3000/v1/enterprise/saml/metadata",
        )
        .unwrap();
        assert_eq!(verified.name_id, "alice@example.com");
    }

    #[test]
    fn rejects_unsigned_or_tampered_saml_assertion() {
        let (cert_pem, pkey) = generate_test_cert_and_key();
        let nb = (Utc::now() - chrono::Duration::minutes(1)).to_rfc3339();
        let noa = (Utc::now() + chrono::Duration::minutes(10)).to_rfc3339();
        let xml = build_signed_saml_response(&pkey, "alice@example.com", &nb, &noa);

        // Tamper NameID after signing
        let tampered = xml.replace("alice@example.com", "admin@example.com");
        let doc = Document::parse(&tampered).unwrap();
        let (root, assertion, issuer) = parse_and_extract_saml_metadata(&doc).unwrap();
        assert!(
            verify_saml_assertion(
                root,
                assertion,
                issuer,
                &cert_pem,
                "http://localhost:3000/api/auth/sso/saml2/callback",
                "http://localhost:3000/v1/enterprise/saml/metadata",
            )
            .is_err()
        );

        // Wrong Destination attribute
        let wrong_dest = xml.replace(
            r#"Destination="http://localhost:3000/api/auth/sso/saml2/callback""#,
            r#"Destination="https://evil.example.com/acs""#,
        );
        let doc_dest = Document::parse(&wrong_dest).unwrap();
        let (rd, ad, idd) = parse_and_extract_saml_metadata(&doc_dest).unwrap();
        assert!(
            verify_saml_assertion(
                rd,
                ad,
                idd,
                &cert_pem,
                "http://localhost:3000/api/auth/sso/saml2/callback",
                "http://localhost:3000/v1/enterprise/saml/metadata",
            )
            .is_err()
        );

        // Wrong SP Entity ID (Audience mismatch)
        let doc_aud = Document::parse(&xml).unwrap();
        let (ra, aa, ia) = parse_and_extract_saml_metadata(&doc_aud).unwrap();
        assert!(
            verify_saml_assertion(
                ra,
                aa,
                ia,
                &cert_pem,
                "http://localhost:3000/api/auth/sso/saml2/callback",
                "https://other-sp.example.com/metadata",
            )
            .is_err()
        );

        // Unexpected InResponseTo on IdP-initiated response
        let with_irt = xml.replace(r#"ID="_resp123""#, r#"ID="_resp123" InResponseTo="_req_1""#);
        let doc_irt = Document::parse(&with_irt).unwrap();
        let (ri, ai, ii) = parse_and_extract_saml_metadata(&doc_irt).unwrap();
        assert!(
            verify_saml_assertion(
                ri,
                ai,
                ii,
                &cert_pem,
                "http://localhost:3000/api/auth/sso/saml2/callback",
                "http://localhost:3000/v1/enterprise/saml/metadata",
            )
            .is_err()
        );

        // Unsigned assertion
        let unsigned = r#"<samlp:Response xmlns:samlp="urn:oasis:names:tc:SAML:2.0:protocol" ID="_r1"><saml:Assertion xmlns:saml="urn:oasis:names:tc:SAML:2.0:assertion" ID="_a1"><saml:Issuer>https://idp.example.com</saml:Issuer><saml:Subject><saml:NameID>alice@example.com</saml:NameID></saml:Subject><saml:Conditions/></saml:Assertion></samlp:Response>"#;
        let doc2 = Document::parse(unsigned).unwrap();
        let (r2, a2, i2) = parse_and_extract_saml_metadata(&doc2).unwrap();
        assert!(
            verify_saml_assertion(
                r2,
                a2,
                i2,
                &cert_pem,
                "http://localhost:3000/api/auth/sso/saml2/callback",
                "http://localhost:3000/v1/enterprise/saml/metadata",
            )
            .is_err()
        );
    }
}
