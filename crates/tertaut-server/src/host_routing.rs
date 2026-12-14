use axum::{
    Json,
    extract::Request,
    http::{HeaderName, HeaderValue, StatusCode, Uri, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::json;

fn extract_request_host(req: &Request) -> String {
    req.headers()
        .get("x-forwarded-host")
        .or_else(|| req.headers().get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .map(|h| {
            h.split(',')
                .next()
                .unwrap_or(h)
                .split(':')
                .next()
                .unwrap_or(h)
                .trim()
                .to_ascii_lowercase()
        })
        .unwrap_or_default()
}

fn is_local_host(host: &str) -> bool {
    host.is_empty() || host == "localhost" || host == "127.0.0.1" || host == "::1"
}

fn is_allowed_api_host_path(path: &str) -> bool {
    path == "/v1"
        || path.starts_with("/v1/")
        || path == "/api"
        || path.starts_with("/api/")
        || path.starts_with("/proxy/")
        || path == "/health"
        || path == "/readyz"
        || path == "/openapi.json"
}

fn redirect_permanent(location: &str) -> Response {
    let mut res = (StatusCode::PERMANENT_REDIRECT, "").into_response();
    if let Ok(val) = HeaderValue::from_str(location) {
        res.headers_mut().insert(header::LOCATION, val);
    }
    res
}

/// Enforces clean domain separation across `tertaut.com`, `api.tertaut.com`, and `docs.tertaut.com`:
/// - `api.*`: API-only surface (JSON root, `robots.txt` Disallow, `X-Robots-Tag: noindex, nofollow`,
///   and 404 JSON for web UI/docs paths).
/// - `docs.*`: rewrites root paths to `/docs/*` while keeping `/vendor`, `/_astro`, `/openapi.json`,
///   and health probes unprefixed; redirects app UI routes to `https://tertaut.com`.
/// - Main production host (`tertaut.com`): permanently redirects `/docs*` to `https://docs.tertaut.com*`.
pub async fn host_routing_middleware(mut req: Request, next: Next) -> Response {
    let host = extract_request_host(&req);
    let is_local = is_local_host(&host);
    let path = req.uri().path().to_string();
    let pq = req
        .uri()
        .path_and_query()
        .map(|v| v.as_str().to_string())
        .unwrap_or_else(|| path.clone());

    if host.starts_with("api.") {
        let mut res = if path == "/robots.txt" {
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
                "User-agent: *\nDisallow: /\n",
            )
                .into_response()
        } else if path == "/" {
            (
                StatusCode::OK,
                Json(json!({
                    "service": "tertaut-api",
                    "status": "ok",
                    "docs": "https://docs.tertaut.com",
                    "app": "https://tertaut.com",
                })),
            )
                .into_response()
        } else if is_allowed_api_host_path(&path) {
            next.run(req).await
        } else {
            (
                StatusCode::NOT_FOUND,
                Json(json!({
                    "error": {
                        "code": "NOT_FOUND",
                        "message": "Endpoint API tidak ditemukan. Gunakan tertaut.com untuk UI web atau docs.tertaut.com untuk dokumentasi."
                    }
                })),
            )
                .into_response()
        };
        res.headers_mut().insert(
            HeaderName::from_static("x-robots-tag"),
            HeaderValue::from_static("noindex, nofollow"),
        );
        return res;
    }

    if host.starts_with("docs.") {
        if !is_local
            && (path.starts_with("/dashboard")
                || path.starts_with("/admin")
                || path.starts_with("/login")
                || path.starts_with("/pay")
                || path.starts_with("/portal")
                || path.starts_with("/pricing")
                || path.starts_with("/reseller")
                || path.starts_with("/about")
                || path.starts_with("/privacy")
                || path.starts_with("/terms")
                || path.starts_with("/contact"))
        {
            return redirect_permanent(&format!("https://tertaut.com{pq}"));
        }

        // Keep shared static assets, APIs, RapiDoc vendor bundle, OpenAPI spec, and health probes unprefixed.
        let skip = path.starts_with("/docs")
            || path.starts_with("/_astro")
            || path.starts_with("/vendor")
            || path == "/openapi.json"
            || path.starts_with("/api")
            || path.starts_with("/v1")
            || path == "/health"
            || path == "/readyz"
            || path == "/robots.txt"
            || path.starts_with("/favicon")
            || path.starts_with("/logo-");
        if !skip {
            let new_path = if path == "/" {
                "/docs/".to_string()
            } else {
                format!("/docs{path}")
            };
            let new_pq = match req.uri().query() {
                Some(q) => format!("{new_path}?{q}"),
                None => new_path,
            };
            if let Ok(uri) = new_pq.parse::<Uri>() {
                *req.uri_mut() = uri;
            }
        }
        return next.run(req).await;
    }

    if !is_local && (path == "/docs" || path.starts_with("/docs/")) {
        let stripped = path.strip_prefix("/docs").unwrap_or("");
        let target_path = if stripped.is_empty() { "/" } else { stripped };
        let target = match req.uri().query() {
            Some(q) => format!("https://docs.tertaut.com{target_path}?{q}"),
            None => format!("https://docs.tertaut.com{target_path}"),
        };
        return redirect_permanent(&target);
    }

    next.run(req).await
}
