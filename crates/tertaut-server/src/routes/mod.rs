mod billing;
mod enterprise;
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
        .not_found_service(ServeFile::new(format!("{dist}/dashboard/index.html")));
    let pay_spa = ServeDir::new(format!("{dist}/pay"))
        .not_found_service(ServeFile::new(format!("{dist}/pay/index.html")));
    let web_site = ServeDir::new(dist)
        .not_found_service(ServeFile::new(format!("{dist}/404.html")));

    Router::new()
        .route("/health", get(health_check))
        .nest("/api/auth", auth_router)
        // Products, Licenses & Migrator
        .route(
            "/v1/products",
            get(products::handle_list_products).post(products::handle_create_product),
        )
        .route(
            "/v1/products/{app_id}",
            patch(products::handle_update_product).delete(products::handle_delete_product),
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
        .route("/v1/products/{app_id}/public-key", get(licensing::handle_get_public_key))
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
        .route("/v1/licenses/issue", post(products::handle_issue_license_s2s))
        .route("/v1/licenses/{license_id}", patch(products::handle_update_license))
        .route("/v1/licenses/{license_id}/revoke", post(products::handle_revoke_license))
        .route(
            "/v1/licenses/{license_id}/activations",
            get(products::handle_list_license_activations),
        )
        .route(
            "/v1/licenses/{license_id}/activations/{activation_id}",
            delete(products::handle_delete_license_activation),
        )
        .route("/v1/migrator/import", post(products::handle_migrator_import))
        .route("/v1/migrator/pull", post(products::handle_migrator_pull))
        // Licensing & Metering Data Plane
        .route("/v1/licenses/activate", post(licensing::handle_activate))
        .route(
            "/v1/licenses/floating/heartbeat",
            post(licensing::handle_floating_heartbeat),
        )
        .route(
            "/v1/licenses/floating/release",
            post(licensing::handle_floating_release),
        )
        .route("/v1/licenses/airgap/exchange", post(licensing::handle_airgap_exchange))
        .route("/v1/metering/sync", post(licensing::handle_metering_sync))
        .route("/v1/metering/summary", get(licensing::handle_metering_summary))
        // Customer Portal & Custom Domains
        .route("/v1/portal/branding", get(portal::handle_portal_branding))
        .route("/v1/portal/magic-link", post(portal::handle_portal_magic_link))
        .route("/v1/portal/verify", post(portal::handle_portal_verify))
        .route("/v1/portal/licenses", get(portal::handle_portal_list_licenses))
        .route("/v1/portal/logout", post(portal::handle_portal_logout))
        .route(
            "/v1/portal/activations/{activation_id}",
            delete(portal::handle_portal_unlink),
        )
        .route(
            "/v1/domains",
            get(portal::handle_list_domains).post(portal::handle_register_domain),
        )
        .route("/v1/domains/{domain_id}", delete(portal::handle_delete_domain))
        .route("/v1/domains/{domain_id}/verify", post(portal::handle_verify_domain))
        // Dual-Track Billing, Checkout, SaaS Plan & Package Proxy
        .route(
            "/v1/account/plan",
            get(billing::handle_get_account_plan).post(billing::handle_update_account_plan),
        )
        .route("/v1/account/ledger", get(billing::handle_list_billing_ledger))
        .route(
            "/v1/account/payouts",
            get(billing::handle_get_payouts).post(billing::handle_request_payout),
        )
        .route("/v1/wallets", get(billing::handle_list_wallets))
        .route("/v1/wallets/topup", post(billing::handle_topup_wallet))
        .route("/v1/wallets/debit", post(billing::handle_debit_wallet))
        .route("/v1/checkout/product/{app_id}", get(billing::handle_get_checkout_product))
        .route("/v1/checkout/validate-coupon", post(billing::handle_validate_coupon))
        .route("/v1/checkout/session", post(billing::handle_create_checkout_session))
        .route("/v1/checkout/complete", post(billing::handle_hosted_checkout_complete))
        .route(
            "/v1/billing-connectors",
            get(billing::handle_list_billing_connectors)
                .post(billing::handle_upsert_billing_connector),
        )
        .route(
            "/v1/billing-connectors/{provider}",
            delete(billing::handle_delete_billing_connector),
        )
        .route("/v1/webhooks/{provider}/{app_id}", post(billing::handle_billing_webhook))
        .route(
            "/v1/proxy-upstreams",
            get(billing::handle_list_proxy_upstreams).post(billing::handle_upsert_proxy_upstream),
        )
        .route(
            "/v1/proxy-upstreams/{upstream_id}",
            delete(billing::handle_delete_proxy_upstream),
        )
        .route("/proxy/{ecosystem}/{app_id}/{*subpath}", get(billing::handle_package_proxy))
        // Reseller, Audit & Enterprise BETA/LAB
        .route(
            "/v1/reseller/orgs",
            get(enterprise::handle_list_resellers).post(enterprise::handle_create_reseller),
        )
        .route("/v1/reseller/orgs/{reseller_id}", delete(enterprise::handle_delete_reseller))
        .route(
            "/v1/reseller/orgs/{reseller_id}/issue",
            post(enterprise::handle_reseller_issue),
        )
        .route("/v1/audit-logs", get(enterprise::handle_audit_logs))
        .route("/v1/audit-logs/verify", get(enterprise::handle_verify_audit_chain))
        .route(
            "/v1/releases",
            get(enterprise::handle_list_releases).post(enterprise::handle_create_release),
        )
        .route("/v1/releases/{release_id}", delete(enterprise::handle_delete_release))
        .route("/v1/releases/{app_id}/check", get(enterprise::handle_check_release_update))
        .route(
            "/v1/outbound-webhooks",
            get(enterprise::handle_list_outbound_webhooks)
                .post(enterprise::handle_create_outbound_webhook),
        )
        .route(
            "/v1/outbound-webhooks/deliveries",
            get(enterprise::handle_list_outbound_webhook_deliveries),
        )
        .route(
            "/v1/outbound-webhooks/{webhook_id}",
            delete(enterprise::handle_delete_outbound_webhook),
        )
        .route(
            "/v1/outbound-webhooks/{webhook_id}/test",
            post(enterprise::handle_test_outbound_webhook),
        )
        .route("/v1/analytics/summary", get(enterprise::handle_analytics_summary))
        .route("/v1/enterprise/saml/metadata", get(enterprise::handle_saml_metadata))
        .route(
            "/v1/enterprise/saml/config",
            get(enterprise::handle_get_saml_config).post(enterprise::handle_upsert_saml_config),
        )
        .route(
            "/v1/enterprise/scim/tokens",
            get(enterprise::handle_list_scim_tokens).post(enterprise::handle_create_scim_token),
        )
        .route(
            "/v1/enterprise/scim/tokens/{token_id}",
            delete(enterprise::handle_delete_scim_token),
        )
        .route(
            "/v1/enterprise/scim/v2/Users",
            get(enterprise::handle_scim_list_users).post(enterprise::handle_scim_create_user),
        )
        .route(
            "/v1/enterprise/scim/v2/Users/{user_id}",
            patch(enterprise::handle_scim_patch_user).delete(enterprise::handle_scim_delete_user),
        )
        // Unified Astro + Vue Frontend
        .nest_service("/dashboard", dashboard_spa)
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
        "engine": "rust-axum-sqlx-ed25519",
        "sandboxMode": state.config.sandbox_mode
    })))
}
