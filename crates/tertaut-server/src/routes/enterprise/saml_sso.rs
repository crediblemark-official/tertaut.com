use std::collections::{BTreeMap, BTreeSet};

use axum::{
    Json,
    extract::State,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
};
use base64::{Engine as _, engine::general_purpose::STANDARD as B64_STD};
use better_auth::__private_core::utils::cookie_utils::create_session_cookie;
use better_auth::integrations::axum::CurrentSession;
use chrono::{DateTime, Utc};
use openssl::{hash::MessageDigest, pkey::PKey, sign::Verifier, x509::X509};
use roxmltree::{Document, Node, NodeId, NodeType};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use super::scim::sync_scim_user_to_auth;
use crate::{
    auth::AppAuthSchema, error::AppError, routes::products::resolve_builder_id,
    services::package_proxy::validate_safe_external_url, state::AppState,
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
    let config = row.map(|r| {
        json!({
            "idpEntityId": r.get::<String, _>("idp_entity_id"),
            "idpSsoUrl": r.get::<String, _>("idp_sso_url"),
            "idpCertificatePem": r.get::<String, _>("idp_certificate_pem"),
            "enabled": r.get::<bool, _>("enabled"),
            "allowedDomains": r.get::<Vec<String>, _>("allowed_domains"),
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

const XMLDSIG_NS: &str = "http://www.w3.org/2000/09/xmldsig#";
const C14N_EXC: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";
const C14N_EXC_COMMENTS: &str = "http://www.w3.org/2001/10/xml-exc-c14n#WithComments";
const C14N_INC: &str = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315";
const C14N_INC_COMMENTS: &str = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315#WithComments";
const TRANSFORM_ENVELOPED: &str = "http://www.w3.org/2000/09/xmldsig#enveloped-signature";

fn find_direct_child<'a, 'input>(
    parent: Node<'a, 'input>,
    local_name: &str,
) -> Option<Node<'a, 'input>> {
    parent
        .children()
        .find(|n| n.is_element() && n.tag_name().name() == local_name)
}

fn direct_children<'a, 'input>(
    parent: Node<'a, 'input>,
    local_name: &str,
) -> Vec<Node<'a, 'input>> {
    parent
        .children()
        .filter(|n| n.is_element() && n.tag_name().name() == local_name)
        .collect()
}

fn element_qname(node: Node<'_, '_>) -> String {
    match node.tag_name().namespace() {
        Some(ns) => {
            if let Some(prefix) = node.lookup_prefix(ns)
                && !prefix.is_empty()
            {
                return format!("{prefix}:{}", node.tag_name().name());
            }
            node.tag_name().name().to_string()
        }
        None => node.tag_name().name().to_string(),
    }
}

fn escape_c14n_text(s: &str, out: &mut String) {
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#xD;"),
            _ => out.push(ch),
        }
    }
}

fn escape_c14n_attr(s: &str, out: &mut String) {
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("&#x9;"),
            '\n' => out.push_str("&#xA;"),
            '\r' => out.push_str("&#xD;"),
            _ => out.push(ch),
        }
    }
}

fn c14n_serialize_node(
    node: Node<'_, '_>,
    exclude_id: Option<NodeId>,
    exclusive: bool,
    with_comments: bool,
    inclusive_prefixes: &BTreeSet<String>,
    rendered_ns: &BTreeMap<String, String>,
    out: &mut String,
) {
    if Some(node.id()) == exclude_id {
        return;
    }

    match node.node_type() {
        NodeType::Element => {
            let qname = element_qname(node);
            out.push('<');
            out.push_str(&qname);

            let mut next_rendered = rendered_ns.clone();
            let mut ns_to_emit: BTreeMap<String, String> = BTreeMap::new();

            if exclusive {
                let mut utilized: BTreeSet<String> = BTreeSet::new();
                if let Some(ns) = node.tag_name().namespace() {
                    let prefix = node.lookup_prefix(ns).unwrap_or("").to_string();
                    utilized.insert(prefix);
                } else {
                    utilized.insert(String::new());
                }
                for attr in node.attributes() {
                    if let Some(ns) = attr.namespace()
                        && let Some(prefix) = node.lookup_prefix(ns)
                        && !prefix.is_empty()
                    {
                        utilized.insert(prefix.to_string());
                    }
                }
                for p in inclusive_prefixes {
                    utilized.insert(p.clone());
                }

                for prefix in utilized {
                    if prefix == "xml" {
                        continue;
                    }
                    let uri = node
                        .namespaces()
                        .find(|ns| ns.name().unwrap_or("") == prefix)
                        .map(|ns| ns.uri().to_string())
                        .unwrap_or_default();
                    let already = next_rendered.get(&prefix).map(String::as_str);
                    if prefix.is_empty() && uri.is_empty() && already.is_none() {
                        continue;
                    }
                    if already != Some(uri.as_str()) {
                        ns_to_emit.insert(prefix.clone(), uri.clone());
                        next_rendered.insert(prefix, uri);
                    }
                }
            } else {
                for ns in node.namespaces() {
                    let prefix = ns.name().unwrap_or("").to_string();
                    if prefix == "xml" {
                        continue;
                    }
                    let uri = ns.uri().to_string();
                    if next_rendered.get(&prefix).map(String::as_str) != Some(uri.as_str()) {
                        ns_to_emit.insert(prefix.clone(), uri.clone());
                        next_rendered.insert(prefix, uri);
                    }
                }
            }

            if let Some(default_uri) = ns_to_emit.remove("") {
                out.push_str(" xmlns=\"");
                escape_c14n_attr(&default_uri, out);
                out.push('"');
            }
            for (prefix, uri) in &ns_to_emit {
                out.push_str(" xmlns:");
                out.push_str(prefix);
                out.push_str("=\"");
                escape_c14n_attr(uri, out);
                out.push('"');
            }

            let mut attrs: Vec<_> = node.attributes().collect();
            attrs.sort_by(|a, b| {
                a.namespace()
                    .unwrap_or("")
                    .cmp(b.namespace().unwrap_or(""))
                    .then_with(|| a.name().cmp(b.name()))
            });
            for attr in attrs {
                let attr_name = match attr.namespace() {
                    Some("http://www.w3.org/XML/1998/namespace") => {
                        format!("xml:{}", attr.name())
                    }
                    Some(ns) => {
                        if let Some(p) = node.lookup_prefix(ns)
                            && !p.is_empty()
                        {
                            format!("{p}:{}", attr.name())
                        } else {
                            attr.name().to_string()
                        }
                    }
                    None => attr.name().to_string(),
                };
                out.push(' ');
                out.push_str(&attr_name);
                out.push_str("=\"");
                escape_c14n_attr(attr.value(), out);
                out.push('"');
            }

            out.push('>');
            for child in node.children() {
                c14n_serialize_node(
                    child,
                    exclude_id,
                    exclusive,
                    with_comments,
                    inclusive_prefixes,
                    &next_rendered,
                    out,
                );
            }
            out.push_str("</");
            out.push_str(&qname);
            out.push('>');
        }
        NodeType::Text => {
            if let Some(t) = node.text() {
                escape_c14n_text(t, out);
            }
        }
        NodeType::Comment if with_comments => {
            if let Some(c) = node.text() {
                out.push_str("<!--");
                out.push_str(c);
                out.push_str("-->");
            }
        }
        NodeType::PI => {
            if let Some(pi) = node.pi() {
                out.push_str("<?");
                out.push_str(pi.target);
                if let Some(v) = pi.value {
                    out.push(' ');
                    out.push_str(v);
                }
                out.push_str("?>");
            }
        }
        _ => {}
    }
}

fn canonicalize_element(
    node: Node<'_, '_>,
    exclude_id: Option<NodeId>,
    algorithm: &str,
    inclusive_prefixes: &BTreeSet<String>,
) -> Result<Vec<u8>, AppError> {
    let (exclusive, with_comments) = match algorithm {
        C14N_EXC => (true, false),
        C14N_EXC_COMMENTS => (true, true),
        C14N_INC => (false, false),
        C14N_INC_COMMENTS => (false, true),
        other => {
            return Err(AppError::Unauthorized(format!(
                "algoritma canonicalization XML-DSig tidak didukung: {other}"
            )));
        }
    };
    let mut out = String::new();
    c14n_serialize_node(
        node,
        exclude_id,
        exclusive,
        with_comments,
        inclusive_prefixes,
        &BTreeMap::new(),
        &mut out,
    );
    Ok(out.into_bytes())
}

fn digest_for_algorithm(alg: &str, data: &[u8]) -> Result<Vec<u8>, AppError> {
    let md = match alg {
        "http://www.w3.org/2001/04/xmlenc#sha256" => MessageDigest::sha256(),
        "http://www.w3.org/2001/04/xmlenc#sha512" => MessageDigest::sha512(),
        "http://www.w3.org/2000/09/xmldsig#sha1" => MessageDigest::sha1(),
        other => {
            return Err(AppError::Unauthorized(format!(
                "algoritma digest XML-DSig tidak didukung: {other}"
            )));
        }
    };
    openssl::hash::hash(md, data)
        .map(|d| d.to_vec())
        .map_err(|e| AppError::Internal(anyhow::anyhow!("openssl digest error: {e}")))
}

fn signature_digest_for_algorithm(alg: &str) -> Result<MessageDigest, AppError> {
    match alg {
        "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256"
        | "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha256" => Ok(MessageDigest::sha256()),
        "http://www.w3.org/2001/04/xmldsig-more#rsa-sha512"
        | "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha512" => Ok(MessageDigest::sha512()),
        "http://www.w3.org/2001/04/xmldsig-more#ecdsa-sha384" => Ok(MessageDigest::sha384()),
        "http://www.w3.org/2000/09/xmldsig#rsa-sha1" => Ok(MessageDigest::sha1()),
        other => Err(AppError::Unauthorized(format!(
            "algoritma signature XML-DSig tidak didukung: {other}"
        ))),
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn verify_xmldsig_node(
    signed_parent: Node<'_, '_>,
    signature_node: Node<'_, '_>,
    cert_pem: &str,
) -> Result<(), AppError> {
    if signature_node.tag_name().namespace() != Some(XMLDSIG_NS) {
        return Err(AppError::Unauthorized(
            "elemen <Signature> tidak menggunakan namespace XML-DSig yang valid".into(),
        ));
    }

    let parent_id = signed_parent.attribute("ID").ok_or_else(|| {
        AppError::Unauthorized("elemen SAML yang ditandatangani wajib memiliki atribut ID".into())
    })?;

    let signed_info = find_direct_child(signature_node, "SignedInfo")
        .ok_or_else(|| AppError::Unauthorized("XML-DSig <SignedInfo> tidak ditemukan".into()))?;
    let sig_value_node = find_direct_child(signature_node, "SignatureValue").ok_or_else(|| {
        AppError::Unauthorized("XML-DSig <SignatureValue> tidak ditemukan".into())
    })?;
    let sig_b64: String = sig_value_node
        .text()
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let sig_bytes = B64_STD.decode(&sig_b64).map_err(|_| {
        AppError::Unauthorized("XML-DSig <SignatureValue> bukan base64 valid".into())
    })?;

    let c14n_alg = find_direct_child(signed_info, "CanonicalizationMethod")
        .and_then(|n| n.attribute("Algorithm"))
        .unwrap_or(C14N_EXC);
    let sig_alg = find_direct_child(signed_info, "SignatureMethod")
        .and_then(|n| n.attribute("Algorithm"))
        .ok_or_else(|| {
            AppError::Unauthorized("XML-DSig <SignatureMethod> tidak ditemukan".into())
        })?;
    let sig_md = signature_digest_for_algorithm(sig_alg)?;

    let refs = direct_children(signed_info, "Reference");
    let reference = refs
        .into_iter()
        .find(|r| r.attribute("URI") == Some(&format!("#{parent_id}")))
        .ok_or_else(|| {
            AppError::Unauthorized(
                "XML-DSig <Reference> tidak mereferensikan ID elemen SAML yang diverifikasi".into(),
            )
        })?;

    let mut ref_c14n_alg = C14N_EXC;
    let mut inclusive_prefixes = BTreeSet::new();
    let mut has_enveloped = false;
    if let Some(transforms) = find_direct_child(reference, "Transforms") {
        for tr in direct_children(transforms, "Transform") {
            match tr.attribute("Algorithm") {
                Some(TRANSFORM_ENVELOPED) => has_enveloped = true,
                Some(alg @ (C14N_EXC | C14N_EXC_COMMENTS | C14N_INC | C14N_INC_COMMENTS)) => {
                    ref_c14n_alg = alg;
                    if let Some(inc_ns) = find_direct_child(tr, "InclusiveNamespaces")
                        && let Some(list) = inc_ns.attribute("PrefixList")
                    {
                        for p in list.split_whitespace() {
                            inclusive_prefixes.insert(if p == "#default" {
                                String::new()
                            } else {
                                p.to_string()
                            });
                        }
                    }
                }
                Some(other) => {
                    return Err(AppError::Unauthorized(format!(
                        "transform XML-DSig tidak didukung: {other}"
                    )));
                }
                None => {}
            }
        }
    }
    if !has_enveloped {
        return Err(AppError::Unauthorized(
            "XML-DSig <Reference> wajib menyertakan transform enveloped-signature".into(),
        ));
    }

    let digest_alg = find_direct_child(reference, "DigestMethod")
        .and_then(|n| n.attribute("Algorithm"))
        .ok_or_else(|| AppError::Unauthorized("XML-DSig <DigestMethod> tidak ditemukan".into()))?;
    let expected_digest_b64: String = find_direct_child(reference, "DigestValue")
        .and_then(|n| n.text())
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let expected_digest = B64_STD
        .decode(&expected_digest_b64)
        .map_err(|_| AppError::Unauthorized("XML-DSig <DigestValue> bukan base64 valid".into()))?;

    let canonical_target = canonicalize_element(
        signed_parent,
        Some(signature_node.id()),
        ref_c14n_alg,
        &inclusive_prefixes,
    )?;
    let actual_digest = digest_for_algorithm(digest_alg, &canonical_target)?;
    if !constant_time_eq(&actual_digest, &expected_digest) {
        return Err(AppError::Unauthorized(
            "verifikasi digest XML-DSig SAML gagal".into(),
        ));
    }

    let canonical_signed_info =
        canonicalize_element(signed_info, None, c14n_alg, &BTreeSet::new())?;

    let cert = X509::from_pem(cert_pem.as_bytes())
        .map_err(|_| AppError::Unauthorized("sertifikat X.509 IdP SAML tidak valid".into()))?;
    let pkey: PKey<_> = cert.public_key().map_err(|_| {
        AppError::Unauthorized("gagal membaca public key dari sertifikat IdP SAML".into())
    })?;
    let mut verifier = Verifier::new(sig_md, &pkey).map_err(|e| {
        AppError::Internal(anyhow::anyhow!("gagal inisialisasi verifier XML-DSig: {e}"))
    })?;
    verifier
        .update(&canonical_signed_info)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("verifier update error: {e}")))?;
    let ok = verifier.verify(&sig_bytes).unwrap_or(false);
    if !ok {
        return Err(AppError::Unauthorized(
            "tanda tangan XML-DSig SAML tidak valid".into(),
        ));
    }

    Ok(())
}

struct VerifiedSamlAssertion {
    assertion_id: String,
    issuer: String,
    name_id: String,
    replay_expires_at: DateTime<Utc>,
}

fn parse_and_extract_saml_metadata<'a, 'input>(
    doc: &'a Document<'input>,
) -> Result<(Node<'a, 'input>, Node<'a, 'input>, String), AppError> {
    let root = doc.root_element();
    if root.tag_name().name() != "Response" {
        return Err(AppError::Unauthorized(
            "SAMLResponse harus memiliki root elemen <Response>".into(),
        ));
    }

    let assertions = direct_children(root, "Assertion");
    if assertions.len() != 1 {
        return Err(AppError::Unauthorized(
            "SAMLResponse harus berisi tepat satu <Assertion>".into(),
        ));
    }
    let assertion = assertions[0];

    let issuer = find_direct_child(assertion, "Issuer")
        .or_else(|| find_direct_child(root, "Issuer"))
        .and_then(|n| n.text())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("SAMLResponse tidak menyertakan Issuer".into()))?
        .to_string();

    Ok((root, assertion, issuer))
}

fn verify_saml_assertion(
    root: Node<'_, '_>,
    assertion: Node<'_, '_>,
    issuer: String,
    cert_pem: &str,
    expected_acs_url: &str,
    expected_sp_entity_id: &str,
) -> Result<VerifiedSamlAssertion, AppError> {
    let assertion_id = assertion
        .attribute("ID")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("SAML <Assertion> wajib memiliki atribut ID".into()))?
        .to_string();

    let dest = root
        .attribute("Destination")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            AppError::Unauthorized("SAMLResponse wajib menyertakan atribut Destination".into())
        })?;
    if dest != expected_acs_url {
        return Err(AppError::Unauthorized(
            "SAMLResponse Destination tidak cocok dengan ACS URL".into(),
        ));
    }
    if root.attribute("InResponseTo").is_some() {
        return Err(AppError::Unauthorized(
            "SAMLResponse InResponseTo tidak didukung pada alur IdP-initiated tanpa AuthnRequest SP".into(),
        ));
    }

    if let Some(sig) = find_direct_child(assertion, "Signature") {
        verify_xmldsig_node(assertion, sig, cert_pem)?;
    } else if let Some(sig) = find_direct_child(root, "Signature") {
        verify_xmldsig_node(root, sig, cert_pem)?;
    } else {
        return Err(AppError::Unauthorized(
            "SAMLResponse wajib ditandatangani (XML-DSig <Signature> tidak ditemukan)".into(),
        ));
    }

    let conditions = find_direct_child(assertion, "Conditions").ok_or_else(|| {
        AppError::Unauthorized("SAML assertion wajib menyertakan <Conditions>".into())
    })?;
    let now = Utc::now();
    if let Some(not_before) = conditions.attribute("NotBefore") {
        let ts = DateTime::parse_from_rfc3339(not_before)
            .map_err(|_| AppError::Unauthorized("format NotBefore SAML tidak valid".into()))?
            .with_timezone(&Utc);
        if now + chrono::Duration::minutes(5) < ts {
            return Err(AppError::Unauthorized(
                "SAML assertion belum berlaku (NotBefore)".into(),
            ));
        }
    }
    let mut replay_expires_at = now + chrono::Duration::minutes(15);
    if let Some(not_on_or_after) = conditions.attribute("NotOnOrAfter") {
        let ts = DateTime::parse_from_rfc3339(not_on_or_after)
            .map_err(|_| AppError::Unauthorized("format NotOnOrAfter SAML tidak valid".into()))?
            .with_timezone(&Utc);
        if now - chrono::Duration::minutes(5) >= ts {
            return Err(AppError::Unauthorized(
                "SAML assertion sudah kedaluwarsa (NotOnOrAfter)".into(),
            ));
        }
        replay_expires_at = ts + chrono::Duration::minutes(5);
    }

    let mut audience_matched = false;
    for aud_restr in direct_children(conditions, "AudienceRestriction") {
        let audiences: Vec<&str> = direct_children(aud_restr, "Audience")
            .into_iter()
            .filter_map(|n| n.text().map(str::trim))
            .filter(|s| !s.is_empty())
            .collect();
        if audiences.contains(&expected_sp_entity_id) {
            audience_matched = true;
        }
    }
    if !audience_matched {
        return Err(AppError::Unauthorized(
            "SAML <Conditions> wajib menyertakan <AudienceRestriction><Audience> yang cocok dengan SP Entity ID".into(),
        ));
    }

    let subject = find_direct_child(assertion, "Subject").ok_or_else(|| {
        AppError::Unauthorized("SAML assertion tidak menyertakan <Subject>".into())
    })?;
    let name_id = find_direct_child(subject, "NameID")
        .and_then(|n| n.text())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Unauthorized("SAMLResponse tidak menyertakan NameID".into()))?
        .to_ascii_lowercase();

    if !name_id.contains('@') {
        return Err(AppError::Unauthorized(
            "SAML NameID harus berupa email valid".into(),
        ));
    }

    Ok(VerifiedSamlAssertion {
        assertion_id,
        issuer,
        name_id,
        replay_expires_at,
    })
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
    let builder_id = resolve_builder_id(&state.db, &session).await?;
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
    use openssl::asn1::Asn1Time;
    use openssl::bn::BigNum;
    use openssl::hash::MessageDigest;
    use openssl::pkey::PKey;
    use openssl::rsa::Rsa;
    use openssl::sign::Signer;
    use openssl::x509::{X509Builder, X509NameBuilder};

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
