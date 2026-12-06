use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::error::AppError;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PlanTier {
    Free,
    IndiePro,
    Scale,
    Enterprise,
}

impl PlanTier {
    pub fn from_str_or_default(raw: Option<&str>) -> Self {
        match raw.unwrap_or("enterprise").to_ascii_lowercase().as_str() {
            "free" => Self::Free,
            "indie_pro" | "pro" | "indie" => Self::IndiePro,
            "scale" => Self::Scale,
            _ => Self::Enterprise,
        }
    }

    pub fn max_active_activations(self) -> Option<i64> {
        match self {
            PlanTier::Free => Some(250),
            PlanTier::IndiePro => Some(2_500),
            PlanTier::Scale => Some(15_000),
            PlanTier::Enterprise => None,
        }
    }

    pub fn max_products(self) -> Option<i64> {
        match self {
            PlanTier::Free => Some(1),
            PlanTier::IndiePro | PlanTier::Scale | PlanTier::Enterprise => None,
        }
    }

    pub fn allows_floating(self) -> bool {
        !matches!(self, PlanTier::Free)
    }

    pub fn allows_custom_domain(self) -> bool {
        matches!(self, PlanTier::Scale | PlanTier::Enterprise)
    }

    pub fn allows_reseller_portal(self) -> bool {
        matches!(self, PlanTier::Scale | PlanTier::Enterprise)
    }

    pub fn allows_airgap(self) -> bool {
        matches!(self, PlanTier::Scale | PlanTier::Enterprise)
    }
}

pub async fn check_activation_quota(db: &PgPool, app_id: &str, tier: PlanTier) -> Result<(), AppError> {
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

pub async fn check_product_quota(db: &PgPool, builder_id: uuid::Uuid, tier: PlanTier) -> Result<(), AppError> {
    let Some(limit) = tier.max_products() else {
        return Ok(());
    };
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects WHERE builder_id = $1")
        .bind(builder_id)
        .fetch_one(db)
        .await?;
    if count >= limit {
        return Err(AppError::Forbidden(format!(
            "product quota reached ({count}/{limit}) for Free tier"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tier_limits_match_blueprint() {
        assert_eq!(PlanTier::Free.max_active_activations(), Some(250));
        assert_eq!(PlanTier::Free.max_products(), Some(1));
        assert!(!PlanTier::Free.allows_floating());
        assert!(PlanTier::IndiePro.allows_floating());
        assert!(!PlanTier::IndiePro.allows_custom_domain());
        assert!(PlanTier::Scale.allows_custom_domain());
        assert!(PlanTier::Scale.allows_reseller_portal());
        assert!(PlanTier::Scale.allows_airgap());
        assert_eq!(PlanTier::Enterprise.max_active_activations(), None);
    }
}
