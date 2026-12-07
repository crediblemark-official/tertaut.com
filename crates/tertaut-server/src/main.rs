use std::net::SocketAddr;

use axum::http::{HeaderName, HeaderValue, Method, header};
use sqlx::postgres::PgPoolOptions;
use tertaut_server::{auth::init_auth, config::Config, routes::build_router, state::AppState};
use tower_http::{
    compression::CompressionLayer,
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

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
            HeaderName::from_static("x-tertaut-license-key"),
            HeaderName::from_static("x-tertaut-signature"),
        ])
        .allow_credentials(true)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "tertaut_server=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let cfg = Config::from_env();
    let db = PgPoolOptions::new()
        .max_connections(20)
        .connect(&cfg.database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&db).await?;

    let auth = init_auth(&cfg).await?;
    let state = AppState::new(db, cfg.clone(), auth);

    let app = build_router(state)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(build_cors_layer(&cfg));

    let addr = SocketAddr::from(([0, 0, 0, 0], cfg.port));
    tracing::info!(
        sandbox_mode = cfg.sandbox_mode,
        production = cfg.is_production,
        "tertaut-server listening on http://{addr}"
    );
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
