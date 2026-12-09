use std::collections::{BTreeMap, BTreeSet};

use base64::{Engine as _, engine::general_purpose::STANDARD as B64_STD};
use chrono::{DateTime, Utc};
use openssl::{hash::MessageDigest, pkey::PKey, sign::Verifier, x509::X509};
use roxmltree::{Document, Node, NodeId, NodeType};

use crate::{error::AppError, services::billing_connectors::constant_time_eq};

const XMLDSIG_NS: &str = "http://www.w3.org/2000/09/xmldsig#";
pub const C14N_EXC: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";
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

pub fn canonicalize_element(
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

pub fn digest_for_algorithm(alg: &str, data: &[u8]) -> Result<Vec<u8>, AppError> {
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

pub struct VerifiedSamlAssertion {
    pub assertion_id: String,
    pub issuer: String,
    pub name_id: String,
    pub replay_expires_at: DateTime<Utc>,
}

pub fn parse_and_extract_saml_metadata<'a, 'input>(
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

pub fn verify_saml_assertion(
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

