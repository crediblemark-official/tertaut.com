use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, Uri, header},
    middleware,
    routing::get,
};
use tertaut_server::host_routing::host_routing_middleware;
use tower::ServiceExt;

// Mirrors production: API routes plus a static-file-like fallback that echoes the
// (possibly rewritten) request path, since the docs rewrite is served by the fallback.
fn test_app() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .fallback(|uri: Uri| async move { uri.path().to_string() })
        .layer(middleware::from_fn(host_routing_middleware))
}

async fn call(host: &str, uri: &str) -> (StatusCode, axum::http::HeaderMap, String) {
    let res = test_app()
        .oneshot(
            Request::builder()
                .uri(uri)
                .header("host", host)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let body = to_bytes(res.into_body(), 1024 * 64).await.unwrap();
    (status, headers, String::from_utf8_lossy(&body).to_string())
}

#[tokio::test]
async fn api_host_is_noindex_and_blocks_web_ui() {
    for (uri, status) in [
        ("/robots.txt", StatusCode::OK),
        ("/", StatusCode::OK),
        ("/health", StatusCode::OK),
        ("/dashboard", StatusCode::NOT_FOUND),
        ("/docs/", StatusCode::NOT_FOUND),
    ] {
        let (s, h, _) = call("api.tertaut.com", uri).await;
        assert_eq!(s, status, "{uri}");
        assert_eq!(h.get("x-robots-tag").unwrap(), "noindex, nofollow", "{uri}");
    }

    let (_, _, body) = call("api.tertaut.com", "/robots.txt").await;
    assert!(body.contains("Disallow: /"));
}

#[tokio::test]
async fn main_host_redirects_docs_to_docs_subdomain() {
    let (s, h, _) = call("tertaut.com", "/docs/guide/getting-started/?tab=curl").await;
    assert_eq!(s, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(
        h.get(header::LOCATION).unwrap(),
        "https://docs.tertaut.com/guide/getting-started/?tab=curl"
    );

    let (s, h, _) = call("tertaut.com", "/docs").await;
    assert_eq!(s, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(
        h.get(header::LOCATION).unwrap(),
        "https://docs.tertaut.com/"
    );
}

#[tokio::test]
async fn localhost_keeps_docs_path_for_development() {
    let (s, _, body) = call("localhost:3000", "/docs/guide/getting-started/").await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(body, "/docs/guide/getting-started/");
}

#[tokio::test]
async fn docs_host_rewrites_root_and_redirects_app_routes() {
    let (_, _, body) = call("docs.tertaut.com", "/guide/getting-started/").await;
    assert_eq!(body, "/docs/guide/getting-started/");

    let (_, _, body) = call("docs.tertaut.com", "/").await;
    assert_eq!(body, "/docs/");

    for path in ["/vendor/rapidoc-min.js", "/openapi.json", "/_astro/x.js"] {
        let (_, _, body) = call("docs.tertaut.com", path).await;
        assert_eq!(body, path);
    }

    let (s, h, _) = call("docs.tertaut.com", "/dashboard").await;
    assert_eq!(s, StatusCode::PERMANENT_REDIRECT);
    assert_eq!(
        h.get(header::LOCATION).unwrap(),
        "https://tertaut.com/dashboard"
    );
}
