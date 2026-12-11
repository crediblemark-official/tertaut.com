pub mod account_plan;
pub mod account_profile;
pub mod billing_connectors;
pub mod billing_webhooks;
pub mod checkout_complete;
pub mod checkout_quote;
pub mod checkout_session;
pub mod checkout_status;
pub mod ledger_payouts;
pub mod package_proxy;
pub mod payout_disburse;
pub mod plan_checkout;
pub mod plan_webhooks;
pub mod product_prices_coupons;
pub mod wallets;

use axum::{
    Router,
    routing::{delete, get, post},
};

pub use account_plan::*;
pub use account_profile::*;
pub use billing_connectors::*;
pub use billing_webhooks::*;
pub use checkout_complete::*;
pub use checkout_quote::*;
pub use checkout_session::*;
pub use checkout_status::*;
pub use ledger_payouts::*;
pub use package_proxy::*;
pub use payout_disburse::*;
pub use plan_checkout::*;
pub use plan_webhooks::*;
pub use product_prices_coupons::*;
pub use wallets::*;

use crate::state::AppState;

pub fn billing_routes() -> Router<AppState> {
    Router::new()
        .route(
            "/v1/account/plan",
            get(handle_get_account_plan).post(handle_update_account_plan),
        )
        .route(
            "/v1/account/profile",
            get(handle_get_account_profile).patch(handle_update_account_profile),
        )
        .route("/v1/account/sessions", get(handle_list_account_sessions))
        .route(
            "/v1/account/sessions/{session_id}",
            delete(handle_revoke_account_session),
        )
        .route(
            "/v1/account/team",
            get(handle_list_team_members).post(handle_invite_team_member),
        )
        .route("/v1/account/team/accept", post(handle_accept_team_invite))
        .route(
            "/v1/account/team/{member_id}",
            delete(handle_remove_team_member),
        )
        .route(
            "/v1/account/distribution-addon",
            post(handle_update_distribution_addon),
        )
        .route(
            "/v1/account/plan/checkout",
            post(handle_create_account_plan_checkout),
        )
        .route(
            "/v1/account/plan/checkout/status",
            get(handle_account_plan_checkout_status),
        )
        .route(
            "/v1/account/plan/checkout/simulate",
            post(handle_simulate_account_plan_checkout),
        )
        .route("/v1/account/ledger", get(handle_list_billing_ledger))
        .route(
            "/v1/account/payouts",
            get(handle_get_payouts).post(handle_request_payout),
        )
        .route(
            "/v1/account/payouts/{payout_id}/status",
            post(handle_update_payout_status),
        )
        .route(
            "/v1/account/payouts/{payout_id}/disburse",
            post(handle_disburse_payout),
        )
        .route(
            "/v1/webhooks/platform/xendit-disbursement",
            post(handle_xendit_disbursement_webhook),
        )
        .route("/v1/wallets", get(handle_list_wallets))
        .route("/v1/wallets/topup", post(handle_topup_wallet))
        .route("/v1/wallets/debit", post(handle_debit_wallet))
        .route(
            "/v1/checkout/product/{app_id}",
            get(handle_get_checkout_product),
        )
        .route("/v1/checkout/validate-coupon", post(handle_validate_coupon))
        .route("/v1/checkout/session", post(handle_create_checkout_session))
        .route(
            "/v1/checkout/status/{transaction_id}",
            get(handle_checkout_status),
        )
        .route(
            "/v1/checkout/complete",
            post(handle_hosted_checkout_complete),
        )
        .route(
            "/v1/billing-connectors",
            get(handle_list_billing_connectors).post(handle_upsert_billing_connector),
        )
        .route(
            "/v1/billing-connectors/{provider}",
            delete(handle_delete_billing_connector),
        )
        .route(
            "/v1/webhooks/platform/{provider}",
            post(handle_platform_subscription_webhook),
        )
        .route(
            "/v1/webhooks/{provider}/{app_id}",
            post(handle_billing_webhook),
        )
        .route(
            "/v1/proxy-upstreams",
            get(handle_list_proxy_upstreams).post(handle_upsert_proxy_upstream),
        )
        .route(
            "/v1/proxy-upstreams/{upstream_id}",
            delete(handle_delete_proxy_upstream),
        )
        .route(
            "/proxy/{ecosystem}/{app_id}/{*subpath}",
            get(handle_package_proxy).head(handle_package_proxy),
        )
}
