use axum::{
    Json,
    extract::{Query, State},
};
use better_auth::integrations::axum::CurrentSession;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::Row;

use crate::{
    auth::AppAuthSchema, error::AppError, routes::products::resolve_builder_id,
    services::tier_guard::PlanTier, state::AppState,
};

pub async fn handle_get_account_plan(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let user_id = builder_id.to_string();
    let sub = sqlx::query(
        "SELECT plan_tier, status, billing_provider, distribution_addon_gb FROM vendor_subscriptions WHERE user_id = $1",
    )
    .bind(&user_id)
    .fetch_optional(&state.db)
    .await?;

    let raw_tier = sub.as_ref().map(|r| r.get::<String, _>("plan_tier"));
    let tier = PlanTier::from_str_or_default(raw_tier.as_deref().or(Some("free")));
    let status = sub
        .as_ref()
        .map(|r| r.get::<String, _>("status"))
        .unwrap_or_else(|| "active".to_string());
    let billing_provider = sub
        .as_ref()
        .and_then(|r| r.get::<Option<String>, _>("billing_provider"));
    let addon_gb: i64 = i64::from(
        sub.as_ref()
            .map(|r| r.get::<i32, _>("distribution_addon_gb"))
            .unwrap_or(0)
            .max(0),
    );

    let active_activations: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM license_activations la
        JOIN licenses l ON l.id = la.license_id
        JOIN projects p ON p.id = l.app_id
        WHERE p.builder_id = $1 AND l.status = 'ACTIVE'
        "#,
    )
    .bind(builder_id)
    .fetch_one(&state.db)
    .await?;

    let active_customers: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(DISTINCT c.id)
        FROM customers c
        JOIN projects p ON p.id = c.app_id
        WHERE p.builder_id = $1
        "#,
    )
    .bind(builder_id)
    .fetch_one(&state.db)
    .await?;

    let total_products: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM projects WHERE builder_id = $1")
            .bind(builder_id)
            .fetch_one(&state.db)
            .await?;

    let month_key = chrono::Utc::now().format("%Y-%m").to_string();
    let dist_bytes_used: i64 = sqlx::query_scalar(
        "SELECT COALESCE(bytes_transferred, 0) FROM distribution_usage_monthly WHERE builder_id = $1 AND month_key = $2 LIMIT 1",
    )
    .bind(builder_id)
    .bind(&month_key)
    .fetch_optional(&state.db)
    .await?
    .unwrap_or(0);
    let dist_limit_bytes = (tier.included_distribution_gb() + addon_gb) * 1_073_741_824;

    Ok(Json(json!({
        "planTier": tier,
        "status": status,
        "billingProvider": billing_provider,
        "sandboxMode": state.config.sandbox_mode,
        "morPricing": {
            "platformFeeBps": tier.mor_platform_fee_bps(),
            "platformFeePct": (tier.mor_platform_fee_bps() as f64) / 100.0,
        },
        "usage": {
            "activeActivations": active_activations,
            "maxActiveActivations": tier.max_active_activations(),
            "activeCustomers": active_customers,
            "maxActiveCustomers": tier.max_active_customers(),
            "productsCount": total_products,
            "maxProducts": tier.max_products(),
            "distributionBytesUsed": dist_bytes_used,
            "distributionLimitBytes": dist_limit_bytes,
            "distributionAddonGb": addon_gb,
        },
        "capabilities": {
            "floating": tier.allows_floating(),
            "customDomain": tier.allows_custom_domain(),
            "resellerPortal": tier.allows_reseller_portal(),
            "airgap": tier.allows_airgap(),
        }
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccountPlanReq {
    plan_tier: String,
    billing_provider: Option<String>,
}

pub async fn handle_update_account_plan(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<UpdateAccountPlanReq>,
) -> Result<Json<Value>, AppError> {
    let user_id = resolve_builder_id(&state.db, &session).await?.to_string();
    let normalized = match req.plan_tier.trim().to_ascii_lowercase().as_str() {
        "free" => "free",
        "starter" => "starter",
        "indie_pro" | "pro" | "indie" => "indie_pro",
        "scale" => "scale",
        "enterprise" => "enterprise",
        other => {
            return Err(AppError::BadRequest(format!(
                "unsupported plan tier: {other}"
            )));
        }
    };

    if normalized != "free" && !state.config.sandbox_mode {
        return Err(AppError::Forbidden(
            "upgrade ke paket berbayar wajib melalui pembayaran checkout terverifikasi (atau aktifkan TERTAUT_SANDBOX_MODE untuk testing lokal)".into(),
        ));
    }

    sqlx::query(
        r#"
        INSERT INTO vendor_subscriptions (user_id, plan_tier, status, billing_provider, updated_at)
        VALUES ($1, $2, 'active', $3, NOW())
        ON CONFLICT (user_id) DO UPDATE
        SET plan_tier = EXCLUDED.plan_tier,
            status = 'active',
            billing_provider = COALESCE(EXCLUDED.billing_provider, vendor_subscriptions.billing_provider),
            updated_at = NOW()
        "#,
    )
    .bind(&user_id)
    .bind(normalized)
    .bind(req.billing_provider.as_deref())
    .execute(&state.db)
    .await?;

    Ok(Json(json!({
        "updated": true,
        "planTier": normalized,
        "status": "active",
        "sandboxMode": state.config.sandbox_mode,
    })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanCheckoutStatusQuery {
    plan_tier: String,
    provider: Option<String>,
    qr_id: Option<String>,
    va_id: Option<String>,
    reference_id: Option<String>,
}

pub async fn handle_account_plan_checkout_status(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Query(q): Query<PlanCheckoutStatusQuery>,
) -> Result<Json<Value>, AppError> {
    let builder_id = resolve_builder_id(&state.db, &session).await?;
    let user_id = builder_id.to_string();
    let normalized = match q.plan_tier.trim().to_ascii_lowercase().as_str() {
        "starter" => "starter",
        "indie_pro" | "pro" | "indie" => "indie_pro",
        "scale" => "scale",
        "enterprise" => "enterprise",
        other => {
            return Err(AppError::BadRequest(format!(
                "unsupported planTier: {other}"
            )));
        }
    };

    let mut paid = false;
    let mut billing_provider = "xendit";
    if q.provider.as_deref() == Some("polar")
        && let Some(polar_token) = state.config.polar_access_token.as_deref()
        && let Some(checkout_id) = q.reference_id.as_deref().filter(|s| !s.trim().is_empty())
    {
        billing_provider = "polar";
        paid = crate::services::billing_connectors::get_polar_checkout_paid(
            &state.http,
            &state.config.polar_api_base,
            polar_token,
            checkout_id,
        )
        .await
        .unwrap_or(false);
    } else if let Some(xendit_key) = state.config.platform_xendit_secret_key.as_deref() {
        if let Some(qr_id) = q.qr_id.as_deref().filter(|s| !s.trim().is_empty()) {
            if let Ok(resp) = state
                .http
                .get(format!(
                    "https://api.xendit.co/qr_codes/{}/payments",
                    qr_id.trim()
                ))
                .header("api-version", "2022-07-31")
                .basic_auth(xendit_key, Some(""))
                .send()
                .await
                && resp.status().is_success()
                && let Ok(val) = resp.json::<Value>().await
            {
                let items = val
                    .as_array()
                    .cloned()
                    .or_else(|| val.get("data").and_then(|d| d.as_array()).cloned())
                    .unwrap_or_default();
                paid = items.iter().any(|p| {
                    matches!(
                        p.get("status").and_then(|s| s.as_str()),
                        Some("SUCCEEDED" | "COMPLETED" | "PAID")
                    )
                });
            }
        } else if let Some(va_id) = q.va_id.as_deref().filter(|s| !s.trim().is_empty()) {
            if let Ok(resp) = state
                .http
                .get(format!(
                    "https://api.xendit.co/callback_virtual_accounts/{}",
                    va_id.trim()
                ))
                .basic_auth(xendit_key, Some(""))
                .send()
                .await
                && resp.status().is_success()
                && let Ok(val) = resp.json::<Value>().await
            {
                let st = val.get("status").and_then(|s| s.as_str()).unwrap_or("");
                paid = matches!(st, "INACTIVE" | "PAID" | "SETTLED");
            }
        } else if let Some(ref_id) = q.reference_id.as_deref().filter(|s| !s.trim().is_empty())
            && let Ok(resp) = state
                .http
                .get(format!(
                    "https://api.xendit.co/v2/invoices?external_id={ref_id}"
                ))
                .basic_auth(xendit_key, Some(""))
                .send()
                .await
            && resp.status().is_success()
            && let Ok(val) = resp.json::<Value>().await
            && let Some(arr) = val.as_array()
        {
            paid = arr.iter().any(|inv| {
                matches!(
                    inv.get("status").and_then(|s| s.as_str()),
                    Some("PAID" | "SETTLED")
                )
            });
        }
    }

    if !paid {
        if let Some(ref_id) = q.reference_id.as_deref().filter(|s| !s.trim().is_empty()) {
            let db_matched: Option<String> = sqlx::query_scalar(
                "SELECT plan_tier FROM vendor_subscriptions WHERE user_id = $1 AND status = 'active' AND external_subscription_id = $2 LIMIT 1",
            )
            .bind(&user_id)
            .bind(ref_id.trim())
            .fetch_optional(&state.db)
            .await?;
            if db_matched.as_deref() == Some(normalized) {
                paid = true;
            }
        }
    } else {
        sqlx::query(
            r#"
            INSERT INTO vendor_subscriptions (user_id, plan_tier, status, billing_provider, external_subscription_id, updated_at)
            VALUES ($1, $2, 'active', $4, $3, NOW())
            ON CONFLICT (user_id) DO UPDATE
            SET plan_tier = EXCLUDED.plan_tier,
                status = 'active',
                billing_provider = $4,
                external_subscription_id = COALESCE(EXCLUDED.external_subscription_id, vendor_subscriptions.external_subscription_id),
                updated_at = NOW()
            "#,
        )
        .bind(&user_id)
        .bind(normalized)
        .bind(q.reference_id.as_deref())
        .bind(billing_provider)
        .execute(&state.db)
        .await?;
    }

    Ok(Json(json!({ "paid": paid, "planTier": normalized })))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistributionAddonReq {
    pub add_gb: i32,
}

pub async fn handle_update_distribution_addon(
    session: CurrentSession<AppAuthSchema>,
    State(state): State<AppState>,
    Json(req): Json<DistributionAddonReq>,
) -> Result<Json<Value>, AppError> {
    let user_id = resolve_builder_id(&state.db, &session).await?.to_string();
    let add_gb = req.add_gb.clamp(0, 5000);
    if !state.config.sandbox_mode && add_gb > 0 {
        return Err(AppError::Forbidden(
            "pembelian add-on bandwidth pada mode live memerlukan checkout terverifikasi".into(),
        ));
    }

    sqlx::query(
        r#"
        INSERT INTO vendor_subscriptions (user_id, plan_tier, status, distribution_addon_gb, updated_at)
        VALUES ($1, 'free', 'active', $2, NOW())
        ON CONFLICT (user_id) DO UPDATE
        SET distribution_addon_gb = vendor_subscriptions.distribution_addon_gb + EXCLUDED.distribution_addon_gb,
            updated_at = NOW()
        "#,
    )
    .bind(&user_id)
    .bind(add_gb)
    .execute(&state.db)
    .await?;

    let total_addon: i32 = sqlx::query_scalar(
        "SELECT COALESCE(distribution_addon_gb, 0) FROM vendor_subscriptions WHERE user_id = $1 LIMIT 1",
    )
    .bind(&user_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(json!({
        "ok": true,
        "distributionAddonGb": total_addon,
    })))
}
