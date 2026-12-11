pub mod analytics;
pub mod audit;
pub mod outbound_webhooks;
pub mod releases;
pub mod resellers;
pub mod saml_sso;
pub mod scim;

use axum::{
    Router,
    routing::{delete, get, patch, post},
};

pub use analytics::*;
pub use audit::*;
pub use outbound_webhooks::*;
pub use releases::*;
pub use resellers::*;
pub use saml_sso::*;
pub use scim::*;

use crate::state::AppState;

pub fn enterprise_routes() -> Router<AppState> {
    Router::new()
        .route("/v1/reseller/me", get(handle_reseller_me))
        .route(
            "/v1/reseller/commissions",
            get(handle_reseller_me_commissions),
        )
        .route(
            "/v1/reseller/orgs",
            get(handle_list_resellers).post(handle_create_reseller),
        )
        .route(
            "/v1/reseller/orgs/{reseller_id}",
            delete(handle_delete_reseller),
        )
        .route(
            "/v1/reseller/orgs/{reseller_id}/issue",
            post(handle_reseller_issue),
        )
        .route(
            "/v1/reseller/orgs/{reseller_id}/commissions",
            get(handle_list_reseller_commissions),
        )
        .route(
            "/v1/reseller/orgs/{reseller_id}/payout",
            post(handle_pay_reseller_commission),
        )
        .route("/v1/audit-logs", get(handle_audit_logs))
        .route("/v1/audit-logs/verify", get(handle_verify_audit_chain))
        .route(
            "/v1/releases",
            get(handle_list_releases).post(handle_create_release),
        )
        .route("/v1/releases/{release_id}", delete(handle_delete_release))
        .route(
            "/v1/releases/{app_id}/check",
            get(handle_check_release_update),
        )
        .route(
            "/v1/releases/{app_id}/latest.json",
            get(handle_release_latest_json),
        )
        .route(
            "/v1/outbound-webhooks",
            get(handle_list_outbound_webhooks).post(handle_create_outbound_webhook),
        )
        .route(
            "/v1/outbound-webhooks/deliveries",
            get(handle_list_outbound_webhook_deliveries),
        )
        .route(
            "/v1/outbound-webhooks/{webhook_id}",
            delete(handle_delete_outbound_webhook),
        )
        .route(
            "/v1/outbound-webhooks/{webhook_id}/test",
            post(handle_test_outbound_webhook),
        )
        .route("/v1/analytics/summary", get(handle_analytics_summary))
        .route(
            "/api/auth/sso/saml2/callback",
            post(handle_saml_acs_callback),
        )
        .route("/v1/enterprise/saml/metadata", get(handle_saml_metadata))
        .route("/v1/enterprise/saml/login", get(handle_saml_login))
        .route(
            "/v1/enterprise/saml/config",
            get(handle_get_saml_config).post(handle_upsert_saml_config),
        )
        .route(
            "/v1/enterprise/scim/tokens",
            get(handle_list_scim_tokens).post(handle_create_scim_token),
        )
        .route(
            "/v1/enterprise/scim/tokens/{token_id}",
            delete(handle_delete_scim_token),
        )
        .route(
            "/v1/enterprise/scim/v2/Users",
            get(handle_scim_list_users).post(handle_scim_create_user),
        )
        .route(
            "/v1/enterprise/scim/v2/Users/{user_id}",
            patch(handle_scim_patch_user).delete(handle_scim_delete_user),
        )
}
