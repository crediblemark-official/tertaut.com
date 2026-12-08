use std::path::Path;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tertaut_core::{
    HardwareSignals, HwidFingerprint, LeaseFormat, OfflineVerifyContext, SignedLicenseLease,
    TertautCoreError, UsageMeterBatch, UsageMeterEvent, VerifiedLease, collect_hardware_signals,
    compute_hwid_fingerprint, compute_portable_hwid, verify_lease_offline, verifying_key_from_b64,
};
use thiserror::Error;
use uuid::Uuid;

pub use tertaut_core;

#[derive(Debug, Error)]
pub enum TertautSdkError {
    #[error("core licensing error: {0}")]
    Core(#[from] TertautCoreError),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[cfg(feature = "online")]
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("server rejected request: {0}")]
    ServerRejected(String),
}

#[derive(Debug, Clone)]
pub struct TertautConfig {
    pub server_url: String,
    pub product_id: String,
    pub public_key_b64: String,
}

#[derive(Clone)]
pub struct TertautClient {
    config: TertautConfig,
    #[cfg(feature = "online")]
    http: reqwest::Client,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct ActivateReq<'a> {
    license_key: &'a str,
    hwid_hash: Option<&'a str>,
    domain: Option<&'a str>,
    device_name: Option<&'a str>,
    format: LeaseFormat,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivateResult {
    pub valid: bool,
    pub license_id: String,
    pub public_key_b64: String,
    pub signed_lease: SignedLicenseLease,
}

impl TertautClient {
    pub fn new(config: TertautConfig) -> Self {
        Self {
            config,
            #[cfg(feature = "online")]
            http: reqwest::Client::new(),
        }
    }

    pub fn fingerprint_device(&self, signals: &HardwareSignals) -> HwidFingerprint {
        compute_hwid_fingerprint(signals, &self.config.product_id)
    }

    /// Collects hardware signals from the current OS and computes a deterministic HWID
    /// whose `primary_hash` uses the cross-SDK portable SHA-256 format.
    pub fn fingerprint_current_device(&self) -> HwidFingerprint {
        let signals = collect_hardware_signals();
        let mut fp = compute_hwid_fingerprint(&signals, &self.config.product_id);
        fp.primary_hash = compute_portable_hwid(
            &self.config.product_id,
            &signals.os_family,
            signals.machine_id.as_deref().unwrap_or(""),
        );
        fp
    }

    /// Legacy BLAKE3 primary hash for transition compatibility with pre-v3.0.1 leases.
    pub fn legacy_hwid_current_device(&self) -> String {
        let signals = collect_hardware_signals();
        compute_hwid_fingerprint(&signals, &self.config.product_id).primary_hash
    }

    /// Computes a cross-SDK portable SHA-256 HWID matching Python, JVM, and FFI SDKs.
    pub fn portable_hwid_current_device(&self) -> String {
        let signals = collect_hardware_signals();
        compute_portable_hwid(
            &self.config.product_id,
            &signals.os_family,
            signals.machine_id.as_deref().unwrap_or(""),
        )
    }

    /// Zero-network Ed25519 offline verification (< 1 ms).
    pub fn verify_offline(
        &self,
        lease: &SignedLicenseLease,
        current_hwid: Option<String>,
        current_domain: Option<String>,
    ) -> Result<VerifiedLease, TertautSdkError> {
        let vk = verifying_key_from_b64(&self.config.public_key_b64)?;
        let verified = verify_lease_offline(
            &vk,
            lease,
            &OfflineVerifyContext {
                now: Utc::now(),
                current_hwid,
                current_domain,
                last_known_clock: None,
                app_build_date: None,
            },
        )?;
        Ok(verified)
    }

    pub fn save_lease_file(
        &self,
        path: impl AsRef<Path>,
        lease: &SignedLicenseLease,
    ) -> Result<(), TertautSdkError> {
        let json = serde_json::to_vec_pretty(lease)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    pub fn load_lease_file(
        &self,
        path: impl AsRef<Path>,
    ) -> Result<SignedLicenseLease, TertautSdkError> {
        let bytes = std::fs::read(path)?;
        Ok(serde_json::from_slice(&bytes)?)
    }

    #[cfg(feature = "online")]
    pub async fn activate(
        &self,
        license_key: &str,
        hwid_hash: Option<&str>,
        device_name: Option<&str>,
    ) -> Result<ActivateResult, TertautSdkError> {
        let url = format!(
            "{}/v1/licenses/activate",
            self.config.server_url.trim_end_matches('/')
        );
        let resp = self
            .http
            .post(url)
            .json(&ActivateReq {
                license_key,
                hwid_hash,
                domain: None,
                device_name,
                format: LeaseFormat::MessagePack,
            })
            .send()
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(TertautSdkError::ServerRejected(format!("{status}: {text}")));
        }

        Ok(resp.json::<ActivateResult>().await?)
    }

    #[cfg(feature = "online")]
    pub async fn sync_metering(&self, events: Vec<UsageMeterEvent>) -> Result<(), TertautSdkError> {
        let url = format!(
            "{}/v1/metering/sync",
            self.config.server_url.trim_end_matches('/')
        );
        let batch = UsageMeterBatch {
            events,
            client_timestamp: Utc::now(),
        };
        let resp = self.http.post(url).json(&batch).send().await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(TertautSdkError::ServerRejected(format!("{status}: {text}")));
        }
        Ok(())
    }

    pub async fn get_customer_info(
        &self,
        api_key: &str,
        email_or_id: &str,
    ) -> Result<serde_json::Value, TertautSdkError> {
        let base = self.config.server_url.trim_end_matches('/');
        let url = format!("{base}/v1/customers/{}/entitlements", email_or_id.trim());
        let resp = self
            .http
            .get(url)
            .header("x-tertaut-api-key", api_key.trim())
            .send()
            .await?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(TertautSdkError::ServerRejected(format!("{status}: {text}")));
        }
        Ok(resp.json().await?)
    }

    pub async fn has_entitlement(
        &self,
        api_key: &str,
        email_or_id: &str,
        entitlement_key: &str,
    ) -> Result<bool, TertautSdkError> {
        let info = self.get_customer_info(api_key, email_or_id).await?;
        Ok(is_entitlement_active(&info, entitlement_key))
    }

    pub fn new_meter_event(
        license_id: Uuid,
        hwid: Option<String>,
        metric_key: impl Into<String>,
        delta: i64,
        recorded_at: DateTime<Utc>,
    ) -> UsageMeterEvent {
        UsageMeterEvent {
            event_id: Uuid::now_v7(),
            license_id,
            hwid,
            metric_key: metric_key.into(),
            delta,
            recorded_at,
        }
    }
}

pub fn is_entitlement_active(info: &serde_json::Value, entitlement_key: &str) -> bool {
    let target = entitlement_key.trim().to_ascii_lowercase();
    info.get("entitlements")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter().any(|e| {
                let key_match = e
                    .get("key")
                    .and_then(|k| k.as_str())
                    .map(|k| k.eq_ignore_ascii_case(&target))
                    .unwrap_or(false);
                let status_ok = matches!(
                    e.get("status").and_then(|s| s.as_str()),
                    Some("ACTIVE") | Some("GRACE_PERIOD")
                );
                key_match && status_ok
            })
        })
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use tertaut_core::{Ed25519KeyPair, LicenseLeasePayload, LicenseType, sign_lease};

    #[test]
    fn sdk_offline_verification_and_file_roundtrip() {
        let kp = Ed25519KeyPair::generate();
        let client = TertautClient::new(TertautConfig {
            server_url: "https://api.tertaut.com".into(),
            product_id: "app_test".into(),
            public_key_b64: kp.public_key_b64(),
        });

        let fp = client.fingerprint_device(&HardwareSignals {
            motherboard_uuid: Some("MB-TEST-1".into()),
            cpu_id: Some("CPU-TEST-1".into()),
            disk_serial: Some("DISK-1".into()),
            machine_id: None,
            os_family: "linux".into(),
        });

        let now = Utc::now();
        let payload = LicenseLeasePayload {
            lease_id: Uuid::now_v7(),
            license_id: Uuid::now_v7(),
            product_id: Uuid::now_v7(),
            tenant_id: "app_test".into(),
            license_type: LicenseType::NodeLocked,
            hwid: Some(fp.primary_hash.clone()),
            domain: None,
            features: vec!["pro".into()],
            entitlements: serde_json::json!({ "pro": true }),
            issued_at: now,
            expires_at: Some(now + Duration::days(30)),
            maintenance_expires_at: None,
            grace_period_days: 7,
            last_verified_at: now,
        };

        let signed = sign_lease(kp.signing_key(), &payload, LeaseFormat::MessagePack).unwrap();
        let tmp = std::env::temp_dir().join(format!("tertaut_lease_{}.json", Uuid::new_v4()));
        client.save_lease_file(&tmp, &signed).unwrap();
        let loaded = client.load_lease_file(&tmp).unwrap();
        let _ = std::fs::remove_file(&tmp);

        let verified = client
            .verify_offline(&loaded, Some(fp.primary_hash), None)
            .unwrap();
        assert_eq!(verified.payload.features, vec!["pro".to_string()]);

        let native_fp = client.fingerprint_current_device();
        assert!(native_fp.primary_hash.starts_with("hwid_"));
    }
}
