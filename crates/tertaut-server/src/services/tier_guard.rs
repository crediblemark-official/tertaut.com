use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PlanTier {
    Free,
    Starter,
    IndiePro,
    Scale,
    Enterprise,
}

impl PlanTier {
    pub fn from_str_or_default(raw: Option<&str>) -> Self {
        match raw.unwrap_or("free").trim().to_ascii_lowercase().as_str() {
            "starter" => Self::Starter,
            "indie_pro" | "pro" | "indie" => Self::IndiePro,
            "scale" => Self::Scale,
            "enterprise" => Self::Enterprise,
            _ => Self::Free,
        }
    }

    pub fn max_active_activations(self) -> Option<i64> {
        match self {
            PlanTier::Free => Some(250),
            PlanTier::Starter => Some(1_000),
            PlanTier::IndiePro => Some(2_500),
            PlanTier::Scale => Some(15_000),
            PlanTier::Enterprise => None,
        }
    }

    pub fn max_active_customers(self) -> Option<i64> {
        self.max_active_activations()
    }

    pub fn max_products(self) -> Option<i64> {
        match self {
            PlanTier::Free => Some(1),
            PlanTier::Starter => Some(3),
            PlanTier::IndiePro | PlanTier::Scale | PlanTier::Enterprise => None,
        }
    }

    pub fn included_distribution_gb(self) -> i64 {
        match self {
            PlanTier::Free => 1,
            PlanTier::Starter => 5,
            PlanTier::IndiePro => 10,
            PlanTier::Scale => 50,
            PlanTier::Enterprise => 250,
        }
    }

    pub fn mor_platform_fee_bps(self) -> i64 {
        match self {
            PlanTier::Free => 300,    // 3.0%
            PlanTier::Starter => 150, // 1.5%
            PlanTier::IndiePro | PlanTier::Scale | PlanTier::Enterprise => 0,
        }
    }

    pub fn allows_floating(self) -> bool {
        true
    }

    pub fn allows_custom_domain(self) -> bool {
        matches!(self, PlanTier::Scale | PlanTier::Enterprise)
    }

    pub fn allows_reseller_portal(self) -> bool {
        matches!(self, PlanTier::Scale | PlanTier::Enterprise)
    }

    pub fn allows_airgap(self) -> bool {
        true
    }
}

pub async fn resolve_vendor_tier(db: &PgPool, builder_id: Uuid) -> Result<PlanTier, AppError> {
    let row = sqlx::query(
        "SELECT plan_tier, status FROM vendor_subscriptions WHERE user_id = $1 LIMIT 1",
    )
    .bind(builder_id.to_string())
    .fetch_optional(db)
    .await?;

    let Some(r) = row else {
        return Ok(PlanTier::Free);
    };
    let status: String = r.get("status");
    if !status.eq_ignore_ascii_case("active") {
        return Ok(PlanTier::Free);
    }
    let raw: String = r.get("plan_tier");
    Ok(PlanTier::from_str_or_default(Some(&raw)))
}

pub async fn resolve_app_owner_tier(db: &PgPool, app_id: &str) -> Result<PlanTier, AppError> {
    let row = sqlx::query(
        r#"
        SELECT vs.plan_tier, vs.status
        FROM projects p
        LEFT JOIN vendor_subscriptions vs ON vs.user_id = p.builder_id::text
        WHERE p.id = $1
        LIMIT 1
        "#,
    )
    .bind(app_id)
    .fetch_optional(db)
    .await?;

    let Some(r) = row else {
        return Ok(PlanTier::Free);
    };
    let status: Option<String> = r.get("status");
    let raw: Option<String> = r.get("plan_tier");
    if status
        .as_deref()
        .map(|s| s.eq_ignore_ascii_case("active"))
        .unwrap_or(false)
    {
        Ok(PlanTier::from_str_or_default(raw.as_deref()))
    } else {
        Ok(PlanTier::Free)
    }
}

pub async fn check_activation_quota(
    db: &PgPool,
    app_id: &str,
    tier: PlanTier,
) -> Result<(), AppError> {
    let Some(limit) = tier.max_active_activations() else {
        return Ok(());
    };

    let count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM license_activations la
        JOIN licenses l ON l.id = la.license_id
        WHERE l.app_id = $1 AND l.status = 'ACTIVE'
        "#,
    )
    .bind(app_id)
    .fetch_one(db)
    .await?;

    if count >= limit {
        return Err(AppError::Forbidden(format!(
            "active activation quota reached ({count}/{limit}) for plan tier"
        )));
    }
    Ok(())
}

pub fn enforce_feature_tier(tier: PlanTier, feature: &str) -> Result<(), AppError> {
    let allowed = match feature {
        "floating" => tier.allows_floating(),
        "custom_domain" => tier.allows_custom_domain(),
        "reseller_portal" => tier.allows_reseller_portal(),
        "airgap" => tier.allows_airgap(),
        _ => true,
    };
    if !allowed {
        return Err(AppError::Forbidden(format!(
            "feature '{feature}' requires a higher plan tier"
        )));
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChannelFeeRule {
    pub mdr_bps: i64,
    pub fixed_fee_idr: i64,
    pub processing_fee_idr: i64,
    pub vat_bps: i64,
    pub min_amount_idr: i64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct XenditFeeSchedule {
    pub qris: ChannelFeeRule,
    pub va: ChannelFeeRule,
    pub ewallet: ChannelFeeRule,
    pub retail: ChannelFeeRule,
    pub card: ChannelFeeRule,
    pub disbursement_fee_idr: i64,
}

impl Default for XenditFeeSchedule {
    fn default() -> Self {
        Self {
            qris: ChannelFeeRule {
                mdr_bps: 70,
                fixed_fee_idr: 0,
                processing_fee_idr: 4_000,
                vat_bps: 1_100,
                min_amount_idr: 10_000,
            },
            va: ChannelFeeRule {
                mdr_bps: 0,
                fixed_fee_idr: 9_000,
                processing_fee_idr: 4_000,
                vat_bps: 1_100,
                min_amount_idr: 20_000,
            },
            ewallet: ChannelFeeRule {
                mdr_bps: 300,
                fixed_fee_idr: 0,
                processing_fee_idr: 4_000,
                vat_bps: 1_100,
                min_amount_idr: 10_000,
            },
            retail: ChannelFeeRule {
                mdr_bps: 0,
                fixed_fee_idr: 9_000,
                processing_fee_idr: 4_000,
                vat_bps: 1_100,
                min_amount_idr: 20_000,
            },
            card: ChannelFeeRule {
                mdr_bps: 290,
                fixed_fee_idr: 2_000,
                processing_fee_idr: 4_000,
                vat_bps: 1_100,
                min_amount_idr: 20_000,
            },
            disbursement_fee_idr: 2_775,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PlatformSettings {
    pub mor_fee_bps: i64,
    pub min_payout_idr: i64,
    pub auto_hold_flagged_payout: bool,
    pub xendit_fee_schedule: XenditFeeSchedule,
}

impl Default for PlatformSettings {
    fn default() -> Self {
        Self {
            mor_fee_bps: 300,
            min_payout_idr: 50_000,
            auto_hold_flagged_payout: true,
            xendit_fee_schedule: XenditFeeSchedule::default(),
        }
    }
}

pub async fn load_platform_settings(db: &PgPool) -> Result<PlatformSettings, AppError> {
    let rows = sqlx::query("SELECT key, value::text AS val_text FROM platform_settings")
        .fetch_all(db)
        .await?;
    let mut cfg = PlatformSettings::default();
    for r in rows {
        let key: String = r.get("key");
        let raw_text: String = r.get("val_text");
        let val: serde_json::Value =
            serde_json::from_str(&raw_text).unwrap_or(serde_json::Value::String(raw_text));
        match key.as_str() {
            "mor_fee_bps" => {
                if let Some(n) = val.as_i64() {
                    cfg.mor_fee_bps = n.clamp(0, 5000);
                }
            }
            "min_payout_idr" => {
                if let Some(n) = val.as_i64() {
                    cfg.min_payout_idr = n.max(0);
                }
            }
            "auto_hold_flagged_payout" => {
                if let Some(b) = val.as_bool() {
                    cfg.auto_hold_flagged_payout = b;
                }
            }
            "xendit_fee_schedule" => {
                if let Ok(parsed) = serde_json::from_value::<XenditFeeSchedule>(val) {
                    cfg.xendit_fee_schedule = parsed;
                }
            }
            _ => {}
        }
    }
    Ok(cfg)
}

pub async fn check_product_and_account_active(db: &PgPool, app_id: &str) -> Result<(), AppError> {
    let row = sqlx::query(
        r#"
        SELECT p.status AS product_status,
               p.suspended_reason AS product_reason,
               b.account_status AS account_status,
               b.suspended_reason AS account_reason
        FROM projects p
        JOIN builders b ON b.id = p.builder_id
        WHERE p.id = $1
        LIMIT 1
        "#,
    )
    .bind(app_id.trim())
    .fetch_optional(db)
    .await?;

    let Some(r) = row else {
        return Ok(());
    };

    let product_status: String = r.get("product_status");
    if product_status.eq_ignore_ascii_case("SUSPENDED")
        || product_status.eq_ignore_ascii_case("ARCHIVED")
    {
        let reason: Option<String> = r.get("product_reason");
        let suffix = reason
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!(": {s}"))
            .unwrap_or_default();
        let verb = if product_status.eq_ignore_ascii_case("ARCHIVED") {
            "diarsipkan"
        } else {
            "ditangguhkan"
        };
        return Err(AppError::Forbidden(format!("produk sedang {verb}{suffix}")));
    }

    let account_status: String = r.get("account_status");
    if account_status.eq_ignore_ascii_case("SUSPENDED") {
        let reason: Option<String> = r.get("account_reason");
        let suffix = reason
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!(": {s}"))
            .unwrap_or_default();
        return Err(AppError::Forbidden(format!(
            "akun vendor sedang ditangguhkan{suffix}"
        )));
    }

    Ok(())
}

pub async fn check_builder_payout_allowed(
    db: &PgPool,
    builder_id: Uuid,
) -> Result<PlatformSettings, AppError> {
    let settings = load_platform_settings(db).await?;
    let row =
        sqlx::query("SELECT account_status, suspended_reason FROM builders WHERE id = $1 LIMIT 1")
            .bind(builder_id)
            .fetch_optional(db)
            .await?;
    if let Some(r) = row {
        let status: String = r.get("account_status");
        let is_suspended = status.eq_ignore_ascii_case("SUSPENDED");
        let is_held_review =
            settings.auto_hold_flagged_payout && status.eq_ignore_ascii_case("UNDER_REVIEW");
        if is_suspended || is_held_review {
            let reason: Option<String> = r.get("suspended_reason");
            let suffix = reason
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| format!(": {s}"))
                .unwrap_or_default();
            return Err(AppError::Forbidden(format!(
                "pencairan dana ditahan karena akun berstatus {status}{suffix}"
            )));
        }
    }
    Ok(settings)
}

pub async fn check_product_quota(
    db: &PgPool,
    builder_id: Uuid,
    tier: PlanTier,
) -> Result<(), AppError> {
    let Some(limit) = tier.max_products() else {
        return Ok(());
    };
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects WHERE builder_id = $1")
        .bind(builder_id)
        .fetch_one(db)
        .await?;
    if count >= limit {
        return Err(AppError::Forbidden(format!(
            "product quota reached ({count}/{limit}) for current tier"
        )));
    }
    Ok(())
}

pub async fn check_distribution_bandwidth(
    db: &PgPool,
    builder_id: Uuid,
    extra_bytes: i64,
) -> Result<(i64, i64, bool), AppError> {
    let sub = sqlx::query(
        "SELECT plan_tier, status, distribution_addon_gb FROM vendor_subscriptions WHERE user_id = $1 LIMIT 1",
    )
    .bind(builder_id.to_string())
    .fetch_optional(db)
    .await?;

    let (tier, addon_gb) = if let Some(r) = sub {
        let status: String = r.get("status");
        let raw_tier: String = r.get("plan_tier");
        let addon: i32 = r.get("distribution_addon_gb");
        let t = if status.eq_ignore_ascii_case("active") {
            PlanTier::from_str_or_default(Some(&raw_tier))
        } else {
            PlanTier::Free
        };
        (t, i64::from(addon.max(0)))
    } else {
        (PlanTier::Free, 0)
    };

    let limit_bytes = (tier.included_distribution_gb() + addon_gb) * 1_073_741_824;
    let month_key = chrono::Utc::now().format("%Y-%m").to_string();
    let used_bytes: i64 = sqlx::query_scalar(
        "SELECT COALESCE(bytes_transferred, 0) FROM distribution_usage_monthly WHERE builder_id = $1 AND month_key = $2 LIMIT 1",
    )
    .bind(builder_id)
    .bind(&month_key)
    .fetch_optional(db)
    .await?
    .unwrap_or(0);

    let over_limit = used_bytes.saturating_add(extra_bytes) > limit_bytes;
    if over_limit && matches!(tier, PlanTier::Free) {
        return Err(AppError::Forbidden(format!(
            "kuota bandwidth Package Proxy Free ({} GB/bln) terlampaui; upgrade ke Starter/Pro atau tambah Add-on",
            tier.included_distribution_gb()
        )));
    }
    Ok((used_bytes, limit_bytes, over_limit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_limits_and_safe_default_match_blueprint() {
        assert_eq!(PlanTier::from_str_or_default(None), PlanTier::Free);
        assert_eq!(
            PlanTier::from_str_or_default(Some("unknown_tier")),
            PlanTier::Free
        );
        assert_eq!(
            PlanTier::from_str_or_default(Some("enterprise")),
            PlanTier::Enterprise
        );
        assert_eq!(PlanTier::Free.max_active_activations(), Some(250));
        assert_eq!(PlanTier::Free.max_products(), Some(1));
        assert!(PlanTier::Free.allows_floating());
        assert!(PlanTier::IndiePro.allows_floating());
        assert!(PlanTier::Free.allows_airgap());
        assert!(!PlanTier::IndiePro.allows_custom_domain());
        assert!(PlanTier::Scale.allows_custom_domain());
        assert!(PlanTier::Scale.allows_reseller_portal());
        assert!(PlanTier::Scale.allows_airgap());
        assert_eq!(PlanTier::Enterprise.max_active_activations(), None);
    }
}
