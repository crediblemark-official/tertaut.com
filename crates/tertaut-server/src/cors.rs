use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::{HeaderName, HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};

#[derive(Clone)]
pub struct CorsConfig {
    pub allowed_origins: Arc<Vec<String>>,
    pub is_production: bool,
}

const ALLOWED_METHODS: &str = "GET, POST, PUT, PATCH, DELETE, OPTIONS";
const ALLOWED_HEADERS: &str = "authorization, content-type, accept, x-tertaut-api-key, x-request-id, x-tertaut-license-key, x-tertaut-signature";

/// Cookie-free public SDK and desktop/client API paths that accept requests from
/// Tauri (`http://localhost:1420`, `tauri://localhost`, `https://tauri.localhost`),
/// Capacitor, Electron, CLI, and third-party web apps.
pub fn is_public_sdk_path(path: &str) -> bool {
    path.starts_with("/v1/licenses/activate")
        || path.starts_with("/v1/licenses/floating/")
        || path.starts_with("/v1/licenses/airgap/")
        || path == "/v1/licenses/issue"
        || path.starts_with("/v1/checkout/")
        || path.starts_with("/v1/metering/")
        || path.starts_with("/v1/releases/")
        || path.starts_with("/v1/portal/")
        || path.starts_with("/v1/customers/")
        || (path.starts_with("/v1/products/")
            && (path.ends_with("/public-key")
                || path.ends_with("/verify")
                || path.ends_with("/sync")))
        || path == "/openapi.json"
        || path == "/health"
        || path == "/healthz"
        || path == "/readyz"
}

fn is_allowed_session_origin(origin: &str, cfg: &CorsConfig) -> bool {
    let normalized = origin.trim_end_matches('/');
    if cfg
        .allowed_origins
        .iter()
        .any(|o| o.eq_ignore_ascii_case(normalized))
    {
        return true;
    }
    !cfg.is_production
        && (normalized.starts_with("http://localhost:")
            || normalized.starts_with("http://127.0.0.1:")
            || normalized == "http://localhost"
            || normalized == "http://127.0.0.1")
}

fn apply_cors_headers(
    headers: &mut axum::http::HeaderMap,
    allow_origin: Option<HeaderValue>,
    allow_credentials: bool,
) {
    headers.insert(header::VARY, HeaderValue::from_static("Origin"));
    let Some(origin_val) = allow_origin else {
        return;
    };
    headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin_val);
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static(ALLOWED_METHODS),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static(ALLOWED_HEADERS),
    );
    headers.insert(
        header::ACCESS_CONTROL_MAX_AGE,
        HeaderValue::from_static("86400"),
    );
    if allow_credentials {
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_CREDENTIALS,
            HeaderValue::from_static("true"),
        );
    }
    headers.insert(
        HeaderName::from_static("access-control-expose-headers"),
        HeaderValue::from_static("x-request-id"),
    );
}

pub async fn cors_middleware(State(cfg): State<CorsConfig>, req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let origin = req
        .headers()
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let (allow_origin, allow_credentials) = if is_public_sdk_path(&path) {
        (Some(HeaderValue::from_static("*")), false)
    } else if let Some(ref orig) = origin {
        if is_allowed_session_origin(orig, &cfg) {
            (HeaderValue::from_str(orig).ok(), true)
        } else {
            (None, false)
        }
    } else {
        (None, false)
    };

    if req.method() == Method::OPTIONS {
        let mut res = StatusCode::NO_CONTENT.into_response();
        apply_cors_headers(res.headers_mut(), allow_origin, allow_credentials);
        return res;
    }

    let mut res = next.run(req).await;
    apply_cors_headers(res.headers_mut(), allow_origin, allow_credentials);
    res
}
