use axum::{
    body::Body,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sqlx::{PgPool, Row};

use crate::{error::AppError, services::audit::record_audit_log};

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
                // Supports either `license_key:` or `user:license_key`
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
        let features: serde_json::Value = lic_row.get("features");
        let has_feat = features.get(&req_feat).and_then(|v| v.as_bool()).unwrap_or(false);
        if !has_feat {
            return Err(AppError::Forbidden(format!(
                "missing required feature '{req_feat}' for package proxy"
            )));
        }
    }

    let base_url: String = upstream.get("upstream_url");
    let token: String = upstream.get("upstream_token");
    let target_url = format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        subpath.trim_start_matches('/')
    );

    let mut req_builder = http.get(&target_url);
    if !token.is_empty() {
        req_builder = req_builder.bearer_auth(token);
    }

    let upstream_resp = req_builder
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("upstream proxy error: {e}")))?;

    let status_code = StatusCode::from_u16(upstream_resp.status().as_u16())
        .unwrap_or(StatusCode::BAD_GATEWAY);
    let content_type = upstream_resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_string();
    let bytes = upstream_resp
        .bytes()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("upstream body error: {e}")))?;

    let lic_id: String = lic_row.get("id");
    let _ = record_audit_log(
        db,
        "package_proxy",
        &lic_id,
        Some(app_id),
        "proxy.fetch",
        ecosystem,
        subpath,
        serde_json::json!({ "status": status_code.as_u16() }),
    )
    .await;

    Ok(Response::builder()
        .status(status_code)
        .header("content-type", content_type)
        .body(Body::from(bytes))
        .unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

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
}
