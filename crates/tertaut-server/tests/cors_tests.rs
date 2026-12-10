use std::sync::Arc;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
    middleware,
    routing::{get, post},
};
use tertaut_server::cors::{CorsConfig, cors_middleware};
use tower::ServiceExt;

fn test_app(is_production: bool) -> Router {
    let cfg = CorsConfig {
        allowed_origins: Arc::new(vec![
            "https://tertaut.com".to_string(),
            "https://docs.tertaut.com".to_string(),
        ]),
        is_production,
    };
    Router::new()
        .route("/v1/checkout/session", post(|| async { "ok" }))
        .route("/v1/licenses/activate", post(|| async { "ok" }))
        .route("/v1/products/app_1/verify", get(|| async { "ok" }))
        .route("/v1/account/profile", get(|| async { "ok" }))
        .layer(middleware::from_fn_with_state(cfg, cors_middleware))
}

#[tokio::test]
async fn public_sdk_routes_allow_tauri_and_client_origins() {
    let app = test_app(true);

    for origin in [
        "http://localhost:1420",
        "tauri://localhost",
        "https://tauri.localhost",
        "https://customer-app.example",
    ] {
        let preflight = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::OPTIONS)
                    .uri("/v1/checkout/session")
                    .header(header::ORIGIN, origin)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(preflight.status(), StatusCode::NO_CONTENT, "{origin}");
        assert_eq!(
            preflight
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .unwrap(),
            "*"
        );
        assert!(
            preflight
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_HEADERS)
                .unwrap()
                .to_str()
                .unwrap()
                .contains("x-tertaut-api-key")
        );

        let post_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/v1/licenses/activate")
                    .header(header::ORIGIN, origin)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(post_resp.status(), StatusCode::OK);
        assert_eq!(
            post_resp
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .unwrap(),
            "*"
        );
    }
}

#[tokio::test]
async fn session_routes_stay_restricted_in_production() {
    let app = test_app(true);

    let denied = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1/account/profile")
                .header(header::ORIGIN, "http://localhost:1420")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(
        denied
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );

    let allowed = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1/account/profile")
                .header(header::ORIGIN, "https://tertaut.com")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        allowed
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .unwrap(),
        "https://tertaut.com"
    );
    assert_eq!(
        allowed
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
            .unwrap(),
        "true"
    );
}
