use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use axum::{
    body::Body,
    http::{HeaderMap, HeaderValue, StatusCode},
    response::Response,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sqlx::{PgPool, Row};

use crate::{error::AppError, services::audit::record_audit_log};

const MAX_PROXY_BODY_BYTES: usize = 50 * 1024 * 1024;

pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_forbidden_ipv4(v4),
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_forbidden_ipv4(mapped);
            }
            is_forbidden_ipv6(v6)
        }
    }
}

fn is_forbidden_ipv4(v4: Ipv4Addr) -> bool {
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || v4.is_multicast()
        // CGNAT 100.64.0.0/10
        || (v4.octets()[0] == 100 && (v4.octets()[1] & 0b1100_0000) == 64)
}

fn is_forbidden_ipv6(v6: Ipv6Addr) -> bool {
    v6.is_loopback()
        || v6.is_unspecified()
        || v6.is_multicast()
        // Unique local fc00::/7
        || (v6.segments()[0] & 0xfe00) == 0xfc00
        // Link-local fe80::/10
        || (v6.segments()[0] & 0xffc0) == 0xfe80
}

pub async fn validate_safe_external_url(raw_url: &str) -> Result<reqwest::Url, AppError> {
    let parsed = reqwest::Url::parse(raw_url.trim())
        .map_err(|_| AppError::BadRequest("URL upstream/webhook tidak valid".into()))?;

    let scheme = parsed.scheme();
    if scheme != "https" && scheme != "http" {
        return Err(AppError::BadRequest("hanya skema http/https yang diizinkan".into()));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::BadRequest("URL tidak boleh mengandung kredensial userinfo".into()));
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::BadRequest("host URL tidak valid".into()))?
        .trim_end_matches('.')
        .to_ascii_lowercase();

    if host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
        || host == "metadata.google.internal"
    {
        return Err(AppError::BadRequest("host internal/localhost tidak diizinkan".into()));
    }

    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_forbidden_ip(ip) {
            return Err(AppError::BadRequest("alamat IP privat/loopback tidak diizinkan".into()));
        }
        return Ok(parsed);
    }

    let port = parsed.port_or_known_default().unwrap_or(443);
    let addrs = tokio::net::lookup_host((host.as_str(), port))
        .await
        .map_err(|_| AppError::BadRequest("gagal melakukan resolusi DNS host target".into()))?;

    let mut resolved_any = false;
    for addr in addrs {
        resolved_any = true;
        if is_forbidden_ip(addr.ip()) {
            return Err(AppError::BadRequest(
                "host mengarah ke alamat IP privat/internal yang dilarang".into(),
            ));
        }
    }
    if !resolved_any {
        return Err(AppError::BadRequest("host tidak memiliki alamat IP".into()));
    }

    Ok(parsed)
}

pub fn validate_safe_subpath(subpath: &str) -> Result<String, AppError> {
    let lower = subpath.to_ascii_lowercase();
    if subpath.contains('\0')
        || subpath.contains('\\')
        || lower.contains("%2e")
        || lower.contains("%00")
        || subpath.contains('?')
        || subpath.contains('#')
    {
        return Err(AppError::BadRequest("subpath tidak valid".into()));
    }
    for seg in subpath.split('/') {
        if seg == ".." || seg == "." {
            return Err(AppError::BadRequest("path traversal tidak diizinkan".into()));
        }
    }
    Ok(subpath.trim_start_matches('/').to_string())
}

pub fn extract_license_key_from_headers(headers: &HeaderMap) -> Option<String> {
    let auth = headers.get("authorization")?.to_str().ok()?;
    if let Some(bearer) = auth.strip_prefix("Bearer ") {
        let trimmed = bearer.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Some(basic) = auth.strip_prefix("Basic ") {
        if let Ok(decoded) = STANDARD.decode(basic.trim()) {
            if let Ok(creds) = String::from_utf8(decoded) {
                let parts: Vec<&str> = creds.splitn(2, ':').collect();
                if parts.len() == 2 {
                    let candidate = if !parts[1].is_empty() { parts[1] } else { parts[0] };
                    if !candidate.trim().is_empty() {
                        return Some(candidate.trim().to_string());
                    }
                }
            }
        }
    }
    None
}

pub async fn proxy_package_request(
    db: &PgPool,
    http: &reqwest::Client,
    app_id: &str,
    ecosystem: &str,
    subpath: &str,
    headers: &HeaderMap,
) -> Result<Response, AppError> {
    let clean_subpath = validate_safe_subpath(subpath)?;
    let license_key = extract_license_key_from_headers(headers)
        .ok_or_else(|| AppError::Unauthorized("missing license key in Authorization header".into()))?;

    let lic_row = sqlx::query(
        "SELECT id, status, expires_at, features FROM licenses WHERE app_id = $1 AND license_key = $2 LIMIT 1",
    )
    .bind(app_id)
    .bind(&license_key)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid license key for package proxy".into()))?;

    let status: String = lic_row.get("status");
    if status != "ACTIVE" {
        return Err(AppError::Forbidden(format!("license status is {status}")));
    }

    if let Some(exp) = lic_row.get::<Option<chrono::DateTime<chrono::Utc>>, _>("expires_at") {
        if chrono::Utc::now() > exp {
            return Err(AppError::Forbidden("license expired".into()));
        }
    }

    let upstream = sqlx::query(
        "SELECT upstream_url, upstream_token, required_feature, enabled FROM package_proxy_upstreams WHERE app_id = $1 AND ecosystem = $2 LIMIT 1",
    )
    .bind(app_id)
    .bind(ecosystem)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("package proxy upstream not configured for {ecosystem}")))?;

    let enabled: bool = upstream.get("enabled");
    if !enabled {
        return Err(AppError::Forbidden("package proxy disabled".into()));
    }

    if let Some(req_feat) = upstream.get::<Option<String>, _>("required_feature") {
        if !req_feat.trim().is_empty() {
            let features: serde_json::Value = lic_row.get("features");
            let has_feat = features.get(&req_feat).and_then(|v| v.as_bool()).unwrap_or(false);
            if !has_feat {
                return Err(AppError::Forbidden(format!(
                    "missing required feature '{req_feat}' for package proxy"
                )));
            }
        }
    }

    let base_url: String = upstream.get("upstream_url");
    let validated_base = validate_safe_external_url(&base_url).await?;
    let token: String = upstream.get("upstream_token");
    let target_url = if clean_subpath.is_empty() {
        validated_base.as_str().trim_end_matches('/').to_string()
    } else {
        format!(
            "{}/{}",
            validated_base.as_str().trim_end_matches('/'),
            clean_subpath
        )
    };

    let mut req_builder = http.get(&target_url);
    if !token.is_empty() {
        req_builder = req_builder.bearer_auth(token);
    }

    let mut upstream_resp = req_builder
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("upstream proxy error: {e}")))?;

    if let Some(len) = upstream_resp.content_length() {
        if len > MAX_PROXY_BODY_BYTES as u64 {
            return Err(AppError::BadRequest("upstream artifact exceeds 50 MB limit".into()));
        }
    }

    let status_code = StatusCode::from_u16(upstream_resp.status().as_u16())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let content_type_str = upstream_resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();

    let mut buf = Vec::new();
    while let Some(chunk) = upstream_resp
        .chunk()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("upstream stream error: {e}")))?
    {
        if buf.len() + chunk.len() > MAX_PROXY_BODY_BYTES {
            return Err(AppError::BadRequest("upstream artifact exceeds 50 MB limit".into()));
        }
        buf.extend_from_slice(&chunk);
    }

    let lic_id: String = lic_row.get("id");
    let _ = record_audit_log(
        db,
        "package_proxy",
        &lic_id,
        Some(app_id),
        "proxy.fetch",
        ecosystem,
        &clean_subpath,
        serde_json::json!({ "status": status_code.as_u16() }),
    )
    .await;

    let mut resp = Response::new(Body::from(buf));
    *resp.status_mut() = status_code;
    if let Ok(hv) = HeaderValue::from_str(&content_type_str) {
        resp.headers_mut().insert(axum::http::header::CONTENT_TYPE, hv);
    }
    Ok(resp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_license_key_from_bearer_or_basic() {
        let mut h = HeaderMap::new();
        h.insert("authorization", HeaderValue::from_static("Bearer TT-1111-2222-3333"));
        assert_eq!(extract_license_key_from_headers(&h).as_deref(), Some("TT-1111-2222-3333"));

        let mut h2 = HeaderMap::new();
        let basic = STANDARD.encode("npm:TT-9999-8888");
        h2.insert("authorization", HeaderValue::from_str(&format!("Basic {basic}")).unwrap());
        assert_eq!(extract_license_key_from_headers(&h2).as_deref(), Some("TT-9999-8888"));
    }

    #[test]
    fn blocks_ssrf_ips_and_path_traversal() {
        assert!(is_forbidden_ip("127.0.0.1".parse().unwrap()));
        assert!(is_forbidden_ip("169.254.169.254".parse().unwrap()));
        assert!(is_forbidden_ip("10.0.0.5".parse().unwrap()));
        assert!(is_forbidden_ip("192.168.1.1".parse().unwrap()));
        assert!(is_forbidden_ip("::1".parse().unwrap()));
        assert!(!is_forbidden_ip("1.1.1.1".parse().unwrap()));

        assert!(validate_safe_subpath("../etc/passwd").is_err());
        assert!(validate_safe_subpath("pkg/%2e%2e/secret").is_err());
        assert_eq!(validate_safe_subpath("/@scope/pkg").unwrap(), "@scope/pkg");
    }
}
