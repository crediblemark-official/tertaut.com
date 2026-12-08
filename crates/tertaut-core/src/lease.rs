use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Duration, Utc};
use ed25519_dalek::{SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    crypto::{sign_bytes, verify_bytes},
    error::TertautCoreError,
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LicenseType {
    NodeLocked,
    Floating,
    PerpetualFallback,
    DomainBound,
    ServerBound,
    HardwareFeature,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LeaseFormat {
    Json,
    MessagePack,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LicenseLeasePayload {
    pub lease_id: Uuid,
    pub license_id: Uuid,
    pub product_id: Uuid,
    pub tenant_id: String,
    pub license_type: LicenseType,
    pub hwid: Option<String>,
    pub domain: Option<String>,
    pub features: Vec<String>,
    pub entitlements: serde_json::Value,
    pub issued_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub maintenance_expires_at: Option<DateTime<Utc>>,
    pub grace_period_days: u32,
    pub last_verified_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignedLicenseLease {
    pub format: LeaseFormat,
    pub payload_b64: String,
    pub signature_b64: String,
}

#[derive(Debug, Clone)]
pub struct OfflineVerifyContext {
    pub now: DateTime<Utc>,
    pub current_hwid: Option<String>,
    pub current_domain: Option<String>,
    pub last_known_clock: Option<DateTime<Utc>>,
    pub app_build_date: Option<DateTime<Utc>>,
}

impl Default for OfflineVerifyContext {
    fn default() -> Self {
        Self {
            now: Utc::now(),
            current_hwid: None,
            current_domain: None,
            last_known_clock: None,
            app_build_date: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedLease {
    pub payload: LicenseLeasePayload,
    pub in_grace_period: bool,
    pub perpetual_fallback_active: bool,
}

pub fn sign_lease(
    signing_key: &SigningKey,
    payload: &LicenseLeasePayload,
    format: LeaseFormat,
) -> Result<SignedLicenseLease, TertautCoreError> {
    let raw = match format {
        LeaseFormat::Json => serde_json::to_vec(payload)
            .map_err(|e| TertautCoreError::InvalidEncoding(e.to_string()))?,
        LeaseFormat::MessagePack => rmp_serde::to_vec_named(payload)
            .map_err(|e| TertautCoreError::InvalidEncoding(e.to_string()))?,
    };
    let payload_b64 = URL_SAFE_NO_PAD.encode(&raw);
    let signature_b64 = sign_bytes(signing_key, &raw);
    Ok(SignedLicenseLease {
        format,
        payload_b64,
        signature_b64,
    })
}

pub fn decode_verified_payload(
    verifying_key: &VerifyingKey,
    lease: &SignedLicenseLease,
) -> Result<LicenseLeasePayload, TertautCoreError> {
    let raw = URL_SAFE_NO_PAD
        .decode(lease.payload_b64.trim())
        .map_err(|e| TertautCoreError::InvalidEncoding(e.to_string()))?;

    verify_bytes(verifying_key, &raw, &lease.signature_b64)?;

    match lease.format {
        LeaseFormat::Json => serde_json::from_slice(&raw)
            .map_err(|e| TertautCoreError::InvalidEncoding(e.to_string())),
        LeaseFormat::MessagePack => rmp_serde::from_slice(&raw)
            .map_err(|e| TertautCoreError::InvalidEncoding(e.to_string())),
    }
}

pub fn verify_lease_offline(
    verifying_key: &VerifyingKey,
    lease: &SignedLicenseLease,
    ctx: &OfflineVerifyContext,
) -> Result<VerifiedLease, TertautCoreError> {
    let raw = URL_SAFE_NO_PAD
        .decode(lease.payload_b64.trim())
        .map_err(|e| TertautCoreError::InvalidEncoding(e.to_string()))?;

    verify_bytes(verifying_key, &raw, &lease.signature_b64)?;

    let payload: LicenseLeasePayload = match lease.format {
        LeaseFormat::Json => serde_json::from_slice(&raw)
            .map_err(|e| TertautCoreError::InvalidEncoding(e.to_string()))?,
        LeaseFormat::MessagePack => rmp_serde::from_slice(&raw)
            .map_err(|e| TertautCoreError::InvalidEncoding(e.to_string()))?,
    };

    if let Some(last_clock) = ctx.last_known_clock {
        if ctx.now + Duration::minutes(5) < last_clock {
            return Err(TertautCoreError::ClockTampered);
        }
    }

    if let Some(expected_hwid) = &payload.hwid {
        match &ctx.current_hwid {
            Some(actual) if actual == expected_hwid => {}
            _ => return Err(TertautCoreError::HwidMismatch),
        }
    }

    if let Some(expected_domain) = &payload.domain {
        match &ctx.current_domain {
            Some(actual) if actual.eq_ignore_ascii_case(expected_domain) => {}
            _ => return Err(TertautCoreError::DomainMismatch),
        }
    }

    let mut in_grace_period = false;
    let mut perpetual_fallback_active = false;

    if payload.license_type == LicenseType::PerpetualFallback {
        if let (Some(maint_exp), Some(build_date)) =
            (payload.maintenance_expires_at, ctx.app_build_date)
        {
            if build_date <= maint_exp {
                perpetual_fallback_active = true;
            }
        }
    }

    if !perpetual_fallback_active {
        if let Some(expires_at) = payload.expires_at {
            if ctx.now > expires_at {
                let grace_deadline =
                    expires_at + Duration::days(i64::from(payload.grace_period_days));
                if ctx.now <= grace_deadline {
                    in_grace_period = true;
                } else {
                    return Err(TertautCoreError::ExpiredLease);
                }
            }
        }

        let refresh_deadline =
            payload.last_verified_at + Duration::days(i64::from(payload.grace_period_days.max(1)));
        if ctx.now > refresh_deadline && payload.license_type == LicenseType::Floating {
            return Err(TertautCoreError::GracePeriodExceeded);
        }
    }

    Ok(VerifiedLease {
        payload,
        in_grace_period,
        perpetual_fallback_active,
    })
}
