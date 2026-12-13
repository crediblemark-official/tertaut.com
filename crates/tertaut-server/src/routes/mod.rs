mod admin;
mod admin_business;
mod admin_extended;
mod admin_managed_payments;
mod billing;
pub use billing::run_payout_reconciler;
mod enterprise;
pub mod entitlements;
mod licensing;
mod portal;
mod products;

use axum::{
    Json, Router,
    extract::State,
    routing::{delete, get, patch, post},
};
use better_auth::integrations::axum::AxumIntegration;
use serde_json::{Value, json};
use tower_http::services::{ServeDir, ServeFile};

use crate::{error::AppError, state::AppState};

pub fn build_router(state: AppState) -> Router {
    let auth_router = state.auth.clone().axum_router_with_state::<AppState>();

    let dist = &state.config.web_dist_dir;
    let dashboard_spa = ServeDir::new(format!("{dist}/dashboard"))
        .fallback(ServeFile::new(format!("{dist}/dashboard/index.html")));
    let pay_spa = ServeDir::new(format!("{dist}/pay"))
        .fallback(ServeFile::new(format!("{dist}/pay/index.html")));
    let admin_spa = ServeDir::new(format!("{dist}/admin"))
        .fallback(ServeFile::new(format!("{dist}/admin/index.html")));
    let web_site =
        ServeDir::new(dist).not_found_service(ServeFile::new(format!("{dist}/404.html")));

    Router::new()
        .route("/health", get(ready_check))
        .route("/healthz", get(liveness_check))
        .route("/readyz", get(ready_check))
        .route("/v1/auth/providers", get(auth_providers))
        .nest("/api/auth", auth_router)
        .merge(product_and_licensing_routes())
        .merge(portal_routes())
        .merge(billing::billing_routes())
        .merge(enterprise::enterprise_routes())
        .merge(admin::admin_routes())
        .nest_service("/dashboard", dashboard_spa)
        .nest_service("/pay", pay_spa)
        .nest_service("/admin", admin_spa)
        .fallback_service(web_site)
        .with_state(state)
}

fn product_and_licensing_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/products",
            get(products::handle_list_products).post(products::handle_create_product),
        )
        .route(
            "/v1/products/{app_id}",
            get(products::handle_verify_product_config)
                .patch(products::handle_update_product)
                .delete(products::handle_delete_product),
        )
        .route(
            "/v1/products/{app_id}/verify",
            get(products::handle_verify_product_config),
        )
        .route(
            "/v1/products/{app_id}/sync",
            post(products::handle_sync_product_config),
        )
        .route(
            "/v1/products/{app_id}/transactions",
            get(products::handle_list_product_transactions),
        )
        .route(
            "/v1/products/{app_id}/prices",
            get(billing::handle_list_product_prices).post(billing::handle_create_product_price),
        )
        .route(
            "/v1/products/{app_id}/prices/{price_id}",
            delete(billing::handle_delete_product_price),
        )
        .route(
            "/v1/products/{app_id}/coupons",
            get(billing::handle_list_product_coupons).post(billing::handle_create_product_coupon),
        )
        .route(
            "/v1/products/{app_id}/coupons/{coupon_id}",
            delete(billing::handle_delete_product_coupon),
        )
        .route(
            "/v1/products/{app_id}/public-key",
            get(licensing::handle_get_public_key),
        )
        .route(
            "/v1/products/{app_id}/rotate-key",
            post(products::handle_rotate_signing_key),
        )
        .route(
            "/v1/products/{app_id}/rotate-api-key",
            post(products::handle_rotate_api_key),
        )
        .route(
            "/v1/licenses",
            get(products::handle_list_licenses).post(products::handle_issue_license),
        )
        .route(
            "/v1/licenses/issue",
            post(products::handle_issue_license_s2s),
        )
        .route(
            "/v1/licenses/{license_id}",
            patch(products::handle_update_license),
        )
        .route(
            "/v1/licenses/{license_id}/revoke",
            post(products::handle_revoke_license),
        )
        .route(
            "/v1/licenses/{license_id}/activations",
            get(products::handle_list_license_activations),
        )
        .route(
            "/v1/licenses/{license_id}/activations/{activation_id}",
            delete(products::handle_delete_license_activation),
        )
        .route(
            "/v1/migrator/import",
            post(products::handle_migrator_import),
        )
        .route("/v1/migrator/pull", post(products::handle_migrator_pull))
        .route("/v1/licenses/activate", post(licensing::handle_activate))
        .route(
            "/v1/licenses/floating/heartbeat",
            post(licensing::handle_floating_heartbeat),
        )
        .route(
            "/v1/licenses/floating/release",
            post(licensing::handle_floating_release),
        )
        .route(
            "/v1/licenses/airgap/exchange",
            post(licensing::handle_airgap_exchange),
        )
        .route("/v1/metering/sync", post(licensing::handle_metering_sync))
        .route(
            "/v1/metering/summary",
            get(licensing::handle_metering_summary),
        )
        .route(
            "/v1/products/{app_id}/entitlements",
            get(entitlements::handle_list_entitlements)
                .post(entitlements::handle_create_entitlement),
        )
        .route(
            "/v1/products/{app_id}/entitlements/{entitlement_id}",
            delete(entitlements::handle_delete_entitlement),
        )
        .route(
            "/v1/products/{app_id}/offerings/{price_id}/entitlements",
            get(entitlements::handle_list_offering_entitlements)
                .post(entitlements::handle_upsert_offering_entitlement),
        )
        .route(
            "/v1/products/{app_id}/offerings/{price_id}/entitlements/{entitlement_id}",
            delete(entitlements::handle_delete_offering_entitlement),
        )
        .route(
            "/v1/products/{app_id}/customers",
            get(entitlements::handle_list_customers).post(entitlements::handle_upsert_customer),
        )
        .route(
            "/v1/products/{app_id}/customers/{customer_id}",
            get(entitlements::handle_get_customer_detail),
        )
        .route(
            "/v1/products/{app_id}/customers/{customer_id}/entitlements",
            post(entitlements::handle_grant_customer_entitlement),
        )
        .route(
            "/v1/products/{app_id}/customers/{customer_id}/entitlements/{entitlement_id}",
            delete(entitlements::handle_revoke_customer_entitlement),
        )
        .route(
            "/v1/customers/{email_or_id}/entitlements",
            get(entitlements::handle_get_customer_entitlements_sdk),
        )
}

fn portal_routes() -> Router<AppState> {
    Router::new()
        .route("/v1/portal/branding", get(portal::handle_portal_branding))
        .route(
            "/v1/portal/magic-link",
            post(portal::handle_portal_magic_link),
        )
        .route("/v1/portal/verify", post(portal::handle_portal_verify))
        .route(
            "/v1/portal/licenses",
            get(portal::handle_portal_list_licenses),
        )
        .route(
            "/v1/portal/invoices",
            get(portal::handle_portal_list_invoices),
        )
        .route(
            "/v1/portal/releases",
            get(portal::handle_portal_list_releases),
        )
        .route("/v1/portal/logout", post(portal::handle_portal_logout))
        .route(
            "/v1/portal/activations/{activation_id}",
            delete(portal::handle_portal_unlink),
        )
        .route(
            "/v1/domains",
            get(portal::handle_list_domains).post(portal::handle_register_domain),
        )
        .route("/v1/domains/tls-verify", get(portal::handle_tls_verify_ask))
        .route(
            "/v1/domains/{domain_id}",
            delete(portal::handle_delete_domain),
        )
        .route(
            "/v1/domains/{domain_id}/verify",
            post(portal::handle_verify_domain),
        )
        .route(
            "/v1/domains/{domain_id}/proxy-config",
            get(portal::handle_domain_proxy_config),
        )
}

async fn auth_providers(State(state): State<AppState>) -> Json<Value> {
    let google =
        state.config.google_client_id.is_some() && state.config.google_client_secret.is_some();
    Json(json!({ "emailPassword": true, "google": google }))
}

async fn liveness_check() -> Json<Value> {
    Json(json!({ "ok": true, "service": "tertaut-server", "version": env!("CARGO_PKG_VERSION") }))
}

async fn ready_check(State(state): State<AppState>) -> Result<Json<Value>, AppError> {
    sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&state.db)
        .await?;
    Ok(Json(json!({
        "ok": true,
        "service": "tertaut-server",
        "version": env!("CARGO_PKG_VERSION"),
        "engine": "rust-axum-sqlx-ed25519",
        "sandboxMode": state.config.sandbox_mode
    })))
}
