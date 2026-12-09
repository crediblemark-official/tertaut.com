use std::{
    collections::{HashMap, VecDeque},
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use axum::{
    Json,
    extract::{ConnectInfo, Request},
    http::{HeaderName, HeaderValue, Method, StatusCode, Uri, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use tertaut_server::{
    auth::init_auth, config::Config, routes::build_router, security::resolve_client_ip,
    state::AppState,
};
use tower_http::{
    compression::CompressionLayer,
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};
use tracing::Instrument;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

async fn request_id_middleware(mut req: Request, next: Next) -> Response {
    let req_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| Uuid::new_v4().to_string());

    if let Ok(val) = HeaderValue::from_str(&req_id) {
        req.headers_mut()
            .insert(HeaderName::from_static("x-request-id"), val);
    }

    let span = tracing::info_span!(
        "http_request",
        request_id = %req_id,
        method = %req.method(),
        uri = %req.uri().path(),
    );

    let mut res = next.run(req).instrument(span).await;
    if let Ok(val) = HeaderValue::from_str(&req_id) {
        res.headers_mut()
            .insert(HeaderName::from_static("x-request-id"), val);
    }
    res
}

#[derive(Clone, Default)]
struct RateLimiter {
    buckets: Arc<Mutex<HashMap<String, VecDeque<Instant>>>>,
}

impl RateLimiter {
    fn check(&self, key: String, max_requests: usize, window: Duration) -> bool {
        let now = Instant::now();
        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        // Bound memory growth under distributed/spoofed IP floods by pruning expired buckets.
        if map.len() > 10_000 {
            map.retain(|_, q| q.back().is_some_and(|t| now.duration_since(*t) <= window));
        }
        let q = map.entry(key).or_default();
        while q.front().is_some_and(|t| now.duration_since(*t) > window) {
            q.pop_front();
        }
        if q.len() >= max_requests {
            return false;
        }
        q.push_back(now);
        true
    }
}

/// Rewrites requests for `docs.*` subdomains (e.g. `docs.tertaut.com`) to `/docs/*`
/// so a single `tertaut-server` container can serve Astro docs at the subdomain root
/// behind Dokploy/Traefik without requiring extra proxy rewrite rules.
async fn docs_host_rewrite_middleware(mut req: Request, next: Next) -> Response {
    // Prefer X-Forwarded-Host when running behind Dokploy/Traefik reverse proxy.
    let host = req
        .headers()
        .get("x-forwarded-host")
        .or_else(|| req.headers().get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .map(|h| h.split(':').next().unwrap_or(h).trim().to_ascii_lowercase())
        .unwrap_or_default();

    if host.starts_with("docs.") {
        let path = req.uri().path();
        // Keep shared static assets, APIs, and health probes unprefixed.
        let skip = path.starts_with("/docs")
            || path.starts_with("/_astro")
            || path.starts_with("/api")
            || path.starts_with("/v1")
            || path.starts_with("/health")
            || path.starts_with("/readyz")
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
    }

    next.run(req).await
}

async fn security_headers_middleware(
    axum::extract::State(is_prod): axum::extract::State<bool>,
    req: Request,
    next: Next,
) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );
    headers.insert(
        HeaderName::from_static("referrer-policy"),
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    if is_prod {
        headers.insert(
            HeaderName::from_static("strict-transport-security"),
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }
    res
}

async fn rate_limit_middleware(
    axum::extract::State(limiter): axum::extract::State<RateLimiter>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    let bucket_cfg = if path.starts_with("/api/auth/") {
        Some(("auth", 60usize))
    } else if path == "/v1/licenses/activate"
        || path.starts_with("/v1/checkout/")
        || path == "/v1/portal/magic-link"
    {
        Some(("public_api", 60usize))
    } else {
        None
    };

    if let Some((prefix, limit)) = bucket_cfg {
        let peer = req
            .extensions()
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0);
        let ip = resolve_client_ip(peer, req.headers()).unwrap_or_else(|| "unknown".into());
        let key = format!("{prefix}:{ip}");
        if !limiter.check(key, limit, Duration::from_secs(60)) {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({ "error": "terlalu banyak permintaan, coba lagi sebentar" })),
            )
                .into_response();
        }
    }

    next.run(req).await
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutdown signal received; draining in-flight requests");
}

fn build_cors_layer(cfg: &Config) -> CorsLayer {
    let allowed = cfg.cors_allowed_origins.clone();
    let is_prod = cfg.is_production;

    CorsLayer::new()
        .allow_origin(AllowOrigin::predicate(move |origin: &HeaderValue, _| {
            let Ok(origin_str) = origin.to_str() else {
                return false;
            };
            let normalized = origin_str.trim_end_matches('/');
            if allowed.iter().any(|o| o.eq_ignore_ascii_case(normalized)) {
                return true;
            }
            if !is_prod
                && (normalized.starts_with("http://localhost:")
                    || normalized.starts_with("http://127.0.0.1:")
                    || normalized == "http://localhost"
                    || normalized == "http://127.0.0.1")
            {
                return true;
            }
            false
        }))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::ACCEPT,
            HeaderName::from_static("x-request-id"),
            HeaderName::from_static("x-tertaut-license-key"),
            HeaderName::from_static("x-tertaut-signature"),
        ])
        .allow_credentials(true)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = Config::from_env();

    let env_filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "tertaut_server=info,tower_http=info".into());
    if cfg.is_production {
        tracing_subscriber::registry()
            .with(env_filter)
            .with(tracing_subscriber::fmt::layer().json())
            .init();
    } else {
        tracing_subscriber::registry()
            .with(env_filter)
            .with(tracing_subscriber::fmt::layer())
            .init();
    }

    let db = PgPoolOptions::new()
        .max_connections(20)
        .connect(&cfg.database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&db).await?;

    let auth = init_auth(&cfg).await?;
    let state = AppState::new(db.clone(), cfg.clone(), auth);

    tokio::spawn(
        tertaut_server::services::outbound_webhooks::run_retry_worker(
            db.clone(),
            state.http.clone(),
        ),
    );
    tokio::spawn(tertaut_server::routes::run_payout_reconciler(
        db,
        state.http.clone(),
        cfg.platform_xendit_secret_key.clone(),
    ));

    let limiter = RateLimiter::default();
    let app = build_router(state)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(middleware::from_fn_with_state(
            cfg.is_production,
            security_headers_middleware,
        ))
        .layer(middleware::from_fn_with_state(
            limiter,
            rate_limit_middleware,
        ))
        .layer(middleware::from_fn(docs_host_rewrite_middleware))
        .layer(middleware::from_fn(request_id_middleware))
        .layer(build_cors_layer(&cfg));

    let addr = SocketAddr::from(([0, 0, 0, 0], cfg.port));
    tracing::info!(
        sandbox_mode = cfg.sandbox_mode,
        production = cfg.is_production,
        "tertaut-server listening on http://{addr}"
    );
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    Ok(())
}
