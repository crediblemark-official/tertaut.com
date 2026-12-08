use axum::{
    Json,
    extract::{Path, Query, State},
    http::HeaderMap,
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::AppAuthSchema,
    error::AppError,
    routes::products::{assert_product_owner, resolve_builder_id},
    services::package_proxy::{proxy_package_request, validate_safe_external_url},
    state::AppState,
};

pub async fn handle_package_proxy(
    State(state): State<AppState>,
    method: axum::http::Method,
    Path((ecosystem, app_id, subpath)): Path<(String, String, String)>,
    headers: HeaderMap,
) -> Result<axum::response::Response, AppError> {
    proxy_package_request(
        &state.db,
        &state.http,
        &method,
        &app_id,
        &ecosystem,
        &subpath,
        &headers,
    )
    .await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyListQuery {
    app_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertProxyUpstreamReq {
    app_id: String,
    ecosystem: String,
    upstream_url: String,
    upstream_token: Option<String>,
    required_feature: Option<String>,
    enabled: Option<bool>,
}

pub async fn handle_list_proxy_upstreams(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<ProxyListQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let rows = if let Some(aid) = q.app_id.as_deref().filter(|s| !s.trim().is_empty()) {
        assert_product_owner(&state.db, builder_id, aid).await?;
        sqlx::query(
            "SELECT id, app_id, ecosystem, upstream_url, required_feature, enabled FROM package_proxy_upstreams WHERE app_id = $1 ORDER BY created_at DESC LIMIT 100",
        )
        .bind(aid)
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query(
            r#"
            SELECT pu.id, pu.app_id, pu.ecosystem, pu.upstream_url, pu.required_feature, pu.enabled
            FROM package_proxy_upstreams pu
            JOIN projects p ON p.id = pu.app_id
            WHERE p.builder_id = $1
            ORDER BY pu.created_at DESC
            LIMIT 100
            "#,
        )
        .bind(builder_id)
        .fetch_all(&state.db)
        .await?
    };

    let upstreams: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "id": r.get::<String, _>("id"),
                "appId": r.get::<String, _>("app_id"),
                "ecosystem": r.get::<String, _>("ecosystem"),
                "upstreamUrl": r.get::<String, _>("upstream_url"),
                "requiredFeature": r.get::<Option<String>, _>("required_feature"),
                "enabled": r.get::<bool, _>("enabled"),
            })
        })
        .collect();
    Ok(Json(json!({ "upstreams": upstreams })))
}

pub async fn handle_upsert_proxy_upstream(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpsertProxyUpstreamReq>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    assert_product_owner(&state.db, builder_id, &req.app_id).await?;

    let eco = req.ecosystem.trim().to_ascii_lowercase();
    if !matches!(
        eco.as_str(),
        "npm" | "composer" | "cargo" | "docker" | "github"
    ) {
        return Err(AppError::BadRequest(format!(
            "unsupported ecosystem: {eco}"
        )));
    }

    let safe_url = validate_safe_external_url(&req.upstream_url).await?;
    let id = format!("pxy_{}", Uuid::now_v7());
    sqlx::query(
        r#"
        INSERT INTO package_proxy_upstreams (id, app_id, ecosystem, upstream_url, upstream_token, required_feature, enabled)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (app_id, ecosystem) DO UPDATE
        SET upstream_url = EXCLUDED.upstream_url,
            upstream_token = CASE WHEN EXCLUDED.upstream_token = '' THEN package_proxy_upstreams.upstream_token ELSE EXCLUDED.upstream_token END,
            required_feature = EXCLUDED.required_feature,
            enabled = EXCLUDED.enabled
        "#,
    )
    .bind(&id)
    .bind(req.app_id.trim())
    .bind(&eco)
    .bind(safe_url.as_str().trim_end_matches('/'))
    .bind(req.upstream_token.as_deref().unwrap_or("").trim())
    .bind(&req.required_feature)
    .bind(req.enabled.unwrap_or(true))
    .execute(&state.db)
    .await?;

    Ok(Json(
        json!({ "saved": true, "appId": req.app_id, "ecosystem": eco }),
    ))
}

pub async fn handle_delete_proxy_upstream(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Path(upstream_id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let res = sqlx::query(
        r#"
        DELETE FROM package_proxy_upstreams pu
        USING projects p
        WHERE pu.app_id = p.id AND pu.id = $1 AND p.builder_id = $2
        "#,
    )
    .bind(&upstream_id)
    .bind(builder_id)
    .execute(&state.db)
    .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("proxy upstream tidak ditemukan".into()));
    }
    Ok(Json(json!({ "deleted": true, "id": upstream_id })))
}
