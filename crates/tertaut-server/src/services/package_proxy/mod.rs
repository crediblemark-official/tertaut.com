pub mod ssrf;

use axum::{
    body::{Body, Bytes},
    http::{HeaderMap, HeaderValue, Method, StatusCode},
    response::Response,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sqlx::{PgPool, Row};

use crate::{error::AppError, services::audit::record_audit_log};
pub use ssrf::{is_forbidden_ip, validate_safe_external_url, validate_safe_subpath};

const MAX_PROXY_BODY_BYTES: usize = 512 * 1024 * 1024;

pub fn extract_license_key_from_headers(headers: &HeaderMap) -> Option<String> {
    let auth = headers.get("authorization")?.to_str().ok()?;
    if let Some(bearer) = auth.strip_prefix("Bearer ") {
        let trimmed = bearer.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    if let Some(basic) = auth.strip_prefix("Basic ")
        && let Ok(decoded) = STANDARD.decode(basic.trim())
        && let Ok(creds) = String::from_utf8(decoded)
    {
        let parts: Vec<&str> = creds.splitn(2, ':').collect();
        if parts.len() == 2 {
            let candidate = if !parts[1].is_empty() {
                parts[1]
            } else {
                parts[0]
            };
            if !candidate.trim().is_empty() {
                return Some(candidate.trim().to_string());
            }
        }
    }
    None
}

pub async fn proxy_package_request(
    db: &PgPool,
    http: &reqwest::Client,
    method: &Method,
    app_id: &str,
    ecosystem: &str,
    subpath: &str,
    headers: &HeaderMap,
) -> Result<Response, AppError> {
    let clean_subpath = validate_safe_subpath(subpath)?;
    let license_key = extract_license_key_from_headers(headers).ok_or_else(|| {
        AppError::Unauthorized("missing license key in Authorization header".into())
    })?;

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

    if let Some(exp) = lic_row.get::<Option<chrono::DateTime<chrono::Utc>>, _>("expires_at")
        && chrono::Utc::now() > exp
    {
        return Err(AppError::Forbidden("license expired".into()));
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

    if let Some(req_feat) = upstream.get::<Option<String>, _>("required_feature")
        && !req_feat.trim().is_empty()
    {
        let features: serde_json::Value = lic_row.get("features");
        let has_feat = features
            .get(&req_feat)
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !has_feat {
            return Err(AppError::Forbidden(format!(
                "missing required feature '{req_feat}' for package proxy"
            )));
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

    let mut req_builder = if method == Method::HEAD {
        http.head(&target_url)
    } else {
        http.get(&target_url)
    };
    if !token.is_empty() {
        req_builder = req_builder.bearer_auth(token);
    }
    if let Some(range) = headers
        .get(axum::http::header::RANGE)
        .and_then(|v| v.to_str().ok())
    {
        req_builder = req_builder.header(reqwest::header::RANGE, range);
    }

    let owner_id: Option<uuid::Uuid> =
        sqlx::query_scalar("SELECT builder_id FROM projects WHERE id = $1 LIMIT 1")
            .bind(app_id)
            .fetch_optional(db)
            .await?;

    if let Some(bid) = owner_id {
        crate::services::tier_guard::check_distribution_bandwidth(db, bid, 0).await?;
    }

    let upstream_resp = req_builder
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("upstream proxy error: {e}")))?;

    let content_len = upstream_resp.content_length();
    if content_len.is_some_and(|len| len > MAX_PROXY_BODY_BYTES as u64) {
        return Err(AppError::BadRequest(
            "upstream artifact exceeds 512 MB limit".into(),
        ));
    }

    let status_code =
        StatusCode::from_u16(upstream_resp.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let resp_headers = upstream_resp.headers().clone();

    let lic_id: String = lic_row.get("id");
    let _ = record_audit_log(
        db,
        "package_proxy",
        &lic_id,
        Some(app_id),
        "proxy.fetch",
        ecosystem,
        &clean_subpath,
        serde_json::json!({ "method": method.as_str(), "status": status_code.as_u16() }),
    )
    .await;

    let body = if method == Method::HEAD {
        Body::empty()
    } else {
        let stream = upstream_resp.bytes_stream();
        let db = db.clone();
        let owner_id = owner_id;
        let month_key = chrono::Utc::now().format("%Y-%m").to_string();
        let transferred = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
        let stream = futures_util::StreamExt::then(stream, move |chunk| {
            let db = db.clone();
            let month_key = month_key.clone();
            let transferred = transferred.clone();
            async move {
                let bytes = chunk.map_err(std::io::Error::other)?;
                let total = transferred
                    .fetch_add(bytes.len() as u64, std::sync::atomic::Ordering::Relaxed)
                    .saturating_add(bytes.len() as u64);
                if total > MAX_PROXY_BODY_BYTES as u64 {
                    return Err(std::io::Error::other(
                        "upstream artifact exceeds 512 MB limit",
                    ));
                }
                if let Some(bid) = owner_id {
                    let _ =
                        record_distribution_bytes(&db, bid, &month_key, bytes.len() as i64).await;
                }
                Ok::<Bytes, std::io::Error>(bytes)
            }
        });
        Body::from_stream(stream)
    };

    let mut resp = Response::new(body);
    *resp.status_mut() = status_code;
    for header_name in [
        reqwest::header::CONTENT_TYPE,
        reqwest::header::CONTENT_LENGTH,
        reqwest::header::CONTENT_RANGE,
        reqwest::header::ACCEPT_RANGES,
    ] {
        if let Some(val) = resp_headers.get(&header_name).and_then(|v| v.to_str().ok())
            && let (Ok(axum_name), Ok(hv)) = (
                axum::http::header::HeaderName::from_bytes(header_name.as_str().as_bytes()),
                HeaderValue::from_str(val),
            )
        {
            resp.headers_mut().insert(axum_name, hv);
        }
    }
    Ok(resp)
}

async fn record_distribution_bytes(
    db: &PgPool,
    builder_id: uuid::Uuid,
    month_key: &str,
    bytes: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO distribution_usage_monthly (builder_id, month_key, bytes_transferred, updated_at)
        VALUES ($1, $2, $3, NOW())
        ON CONFLICT (builder_id, month_key) DO UPDATE
        SET bytes_transferred = distribution_usage_monthly.bytes_transferred + EXCLUDED.bytes_transferred,
            updated_at = NOW()
        "#,
    )
    .bind(builder_id)
    .bind(month_key)
    .bind(bytes)
    .execute(db)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_license_key_from_bearer_or_basic() {
        let mut h = HeaderMap::new();
        h.insert(
            "authorization",
            HeaderValue::from_static("Bearer TT-1111-2222-3333"),
        );
        assert_eq!(
            extract_license_key_from_headers(&h).as_deref(),
            Some("TT-1111-2222-3333")
        );

        let mut h2 = HeaderMap::new();
        let basic = STANDARD.encode("npm:TT-9999-8888");
        h2.insert(
            "authorization",
            HeaderValue::from_str(&format!("Basic {basic}")).unwrap(),
        );
        assert_eq!(
            extract_license_key_from_headers(&h2).as_deref(),
            Some("TT-9999-8888")
        );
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
