mod billing;
mod enterprise;
mod licensing;
mod portal;
mod products;

use axum::{
    Json, Router,
    extract::State,
    routing::{delete, get, post},
};
use better_auth::integrations::axum::AxumIntegration;
use serde_json::{Value, json};
use tower_http::services::{ServeDir, ServeFile};

use crate::{error::AppError, state::AppState};

pub fn build_router(state: AppState) -> Router {
    let auth_router = state.auth.clone().axum_router_with_state::<AppState>();

    let dist = &state.config.web_dist_dir;
    let dashboard_spa = ServeDir::new(format!("{dist}/dashboard"))
        .not_found_service(ServeFile::new(format!("{dist}/dashboard/index.html")));
    let panel_spa = ServeDir::new(format!("{dist}/panel"))
        .not_found_service(ServeFile::new(format!("{dist}/panel/index.html")));
    let pay_spa = ServeDir::new(format!("{dist}/pay"))
        .not_found_service(ServeFile::new(format!("{dist}/pay/index.html")));
    let web_site = ServeDir::new(dist)
        .not_found_service(ServeFile::new(format!("{dist}/404.html")));

    Router::new()
        .route("/health", get(health_check))
        .nest("/api/auth", auth_router)
        // Products, Licenses & Migrator
        .route("/v1/products", get(products::handle_list_products).post(products::handle_create_product))
        .route("/v1/products/{app_id}/public-key", get(licensing::handle_get_public_key))
        .route("/v1/licenses", get(products::handle_list_licenses).post(products::handle_issue_license))
        .route("/v1/licenses/{license_id}/revoke", post(products::handle_revoke_license))
        .route("/v1/migrator/import", post(products::handle_migrator_import))
        .route("/v1/migrator/pull", post(products::handle_migrator_pull))
        // Licensing & Metering Data Plane
        .route("/v1/licenses/activate", post(licensing::handle_activate))
        .route("/v1/licenses/floating/heartbeat", post(licensing::handle_floating_heartbeat))
        .route("/v1/licenses/floating/release", post(licensing::handle_floating_release))
        .route("/v1/licenses/airgap/exchange", post(licensing::handle_airgap_exchange))
        .route("/v1/metering/sync", post(licensing::handle_metering_sync))
        .route("/v1/metering/summary", get(licensing::handle_metering_summary))
        // Customer Portal & Custom Domains
        .route("/v1/portal/branding", get(portal::handle_portal_branding))
        .route("/v1/portal/magic-link", post(portal::handle_portal_magic_link))
        .route("/v1/portal/verify", post(portal::handle_portal_verify))
        .route("/v1/portal/activations/{activation_id}", delete(portal::handle_portal_unlink))
        .route("/v1/domains", get(portal::handle_list_domains).post(portal::handle_register_domain))
        .route("/v1/domains/{domain_id}/verify", post(portal::handle_verify_domain))
        // Dual-Track Billing, SaaS Plan & Package Proxy
        .route("/v1/account/plan", get(billing::handle_get_account_plan).post(billing::handle_update_account_plan))
        .route("/v1/account/ledger", get(billing::handle_list_billing_ledger))
        .route("/v1/billing-connectors", get(billing::handle_list_billing_connectors).post(billing::handle_upsert_billing_connector))
        .route("/v1/webhooks/{provider}/{app_id}", post(billing::handle_billing_webhook))
        .route("/v1/proxy-upstreams", get(billing::handle_list_proxy_upstreams).post(billing::handle_upsert_proxy_upstream))
        .route("/proxy/{ecosystem}/{app_id}/{*subpath}", get(billing::handle_package_proxy))
        // Reseller, Audit & Enterprise SAML/SCIM
        .route("/v1/reseller/orgs", get(enterprise::handle_list_resellers).post(enterprise::handle_create_reseller))
        .route("/v1/reseller/orgs/{reseller_id}/issue", post(enterprise::handle_reseller_issue))
        .route("/v1/audit-logs", get(enterprise::handle_audit_logs))
        .route("/v1/enterprise/saml/metadata", get(enterprise::handle_saml_metadata))
        .route("/v1/enterprise/scim/v2/Users", get(enterprise::handle_scim_list_users).post(enterprise::handle_scim_create_user))
        // Unified Astro + Vue Frontend
        .nest_service("/dashboard", dashboard_spa)
        .nest_service("/panel", panel_spa)
        .nest_service("/pay", pay_spa)
        .fallback_service(web_site)
        .with_state(state)
}

async fn health_check(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.db)
        .await?;
    Ok(Json(json!({
        "ok": true,
        "service": "tertaut-server",
        "version": env!("CARGO_PKG_VERSION"),
        "engine": "rust-axum-sqlx-ed25519"
    })))
}
