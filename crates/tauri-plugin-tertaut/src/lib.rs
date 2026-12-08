use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Manager, Runtime, State};
use tertaut_sdk::tertaut_core::{
    HwidFingerprint, SignedLicenseLease, UsageMeterEvent, VerifiedLease,
};
use tertaut_sdk::{TertautClient, TertautConfig, TertautSdkError};
use thiserror::Error;
use tokio::sync::RwLock;

pub use tertaut_sdk;

#[derive(Debug, Error)]
pub enum PluginError {
    #[error(transparent)]
    Sdk(#[from] TertautSdkError),
    #[error("no active license found")]
    NotActivated,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("tauri error: {0}")]
    Tauri(String),
}

impl Serialize for PluginError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TertautPluginConfig {
    pub server_url: String,
    pub product_id: String,
    pub public_key_b64: String,
    #[serde(default = "default_lease_filename")]
    pub lease_filename: String,
}

fn default_lease_filename() -> String {
    "tertaut_lease.json".to_string()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseStatusDto {
    pub active: bool,
    pub in_grace_period: bool,
    pub license_id: Option<String>,
    pub features: Vec<String>,
    pub entitlements: serde_json::Value,
    pub expires_at: Option<String>,
    pub hwid_hash: String,
}

pub struct TertautPluginState {
    pub client: Arc<RwLock<TertautClient>>,
    pub lease_path: PathBuf,
    pub cached_lease: Arc<RwLock<Option<VerifiedLease>>>,
    pub pending_events: Arc<RwLock<Vec<UsageMeterEvent>>>,
}

impl TertautPluginState {
    pub fn new(config: TertautPluginConfig, data_dir: impl AsRef<Path>) -> Self {
        let lease_path = data_dir.as_ref().join(&config.lease_filename);
        let client = TertautClient::new(TertautConfig {
            server_url: config.server_url,
            product_id: config.product_id,
            public_key_b64: config.public_key_b64,
        });
        Self {
            client: Arc::new(RwLock::new(client)),
            lease_path,
            cached_lease: Arc::new(RwLock::new(None)),
            pending_events: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub async fn reconfigure(
        &self,
        server_url: String,
        product_id: String,
        public_key_b64: String,
    ) {
        let next = TertautClient::new(TertautConfig {
            server_url,
            product_id,
            public_key_b64,
        });
        *self.client.write().await = next;
    }

    pub async fn verify_and_store_lease(
        &self,
        signed: &SignedLicenseLease,
        persist: bool,
    ) -> Result<LicenseStatusDto, PluginError> {
        let client = self.client.read().await.clone();
        let fp = client.fingerprint_current_device();
        let verified = match client.verify_offline(signed, Some(fp.primary_hash.clone()), None) {
            Ok(v) => v,
            Err(_) => {
                let legacy = client.legacy_hwid_current_device();
                client.verify_offline(signed, Some(legacy), None)?
            }
        };

        if persist {
            if let Some(parent) = self.lease_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            client.save_lease_file(&self.lease_path, signed)?;
        }

        let dto = status_from_verified(&verified, fp.primary_hash);
        *self.cached_lease.write().await = Some(verified);
        Ok(dto)
    }

    pub async fn verify_cached_file(&self) -> Result<LicenseStatusDto, PluginError> {
        let client = self.client.read().await.clone();
        let fp = client.fingerprint_current_device();
        if !self.lease_path.exists() {
            return Ok(LicenseStatusDto {
                active: false,
                in_grace_period: false,
                license_id: None,
                features: vec![],
                entitlements: serde_json::json!({}),
                expires_at: None,
                hwid_hash: fp.primary_hash,
            });
        }

        let signed = client.load_lease_file(&self.lease_path)?;
        self.verify_and_store_lease(&signed, false).await
    }

    pub async fn enqueue_usage(
        &self,
        metric_key: String,
        delta: i64,
    ) -> Result<usize, PluginError> {
        let guard = self.cached_lease.read().await;
        let verified = guard.as_ref().ok_or(PluginError::NotActivated)?;
        let fp = self.client.read().await.fingerprint_current_device();
        let event = TertautClient::new_meter_event(
            verified.payload.license_id,
            Some(fp.primary_hash),
            metric_key,
            delta,
            Utc::now(),
        );
        let mut queue = self.pending_events.write().await;
        queue.push(event);
        Ok(queue.len())
    }
}

fn status_from_verified(verified: &VerifiedLease, hwid_hash: String) -> LicenseStatusDto {
    LicenseStatusDto {
        active: true,
        in_grace_period: verified.in_grace_period,
        license_id: Some(verified.payload.license_id.to_string()),
        features: verified.payload.features.clone(),
        entitlements: verified.payload.entitlements.clone(),
        expires_at: verified.payload.expires_at.map(|dt| dt.to_rfc3339()),
        hwid_hash,
    }
}

#[tauri::command]
async fn configure_client(
    state: State<'_, TertautPluginState>,
    server_url: String,
    product_id: String,
    public_key_b64: String,
) -> Result<(), PluginError> {
    state
        .reconfigure(server_url, product_id, public_key_b64)
        .await;
    Ok(())
}

#[tauri::command]
async fn get_device_hwid(
    state: State<'_, TertautPluginState>,
) -> Result<HwidFingerprint, PluginError> {
    Ok(state.client.read().await.fingerprint_current_device())
}

#[tauri::command]
async fn activate_license(
    state: State<'_, TertautPluginState>,
    license_key: String,
    device_name: Option<String>,
) -> Result<LicenseStatusDto, PluginError> {
    let client = state.client.read().await.clone();
    let fp = client.fingerprint_current_device();
    let res = client
        .activate(&license_key, Some(&fp.primary_hash), device_name.as_deref())
        .await?;
    state.verify_and_store_lease(&res.signed_lease, true).await
}

#[tauri::command]
async fn verify_cached_license(
    state: State<'_, TertautPluginState>,
) -> Result<LicenseStatusDto, PluginError> {
    state.verify_cached_file().await
}

#[tauri::command]
async fn track_usage(
    state: State<'_, TertautPluginState>,
    metric_key: String,
    delta: i64,
) -> Result<usize, PluginError> {
    state.enqueue_usage(metric_key, delta).await
}

#[tauri::command]
async fn sync_usage(state: State<'_, TertautPluginState>) -> Result<usize, PluginError> {
    let events = {
        let mut queue = state.pending_events.write().await;
        std::mem::take(&mut *queue)
    };
    let count = events.len();
    if count > 0 {
        let client = state.client.read().await.clone();
        if let Err(err) = client.sync_metering(events.clone()).await {
            let mut queue = state.pending_events.write().await;
            queue.splice(0..0, events);
            return Err(err.into());
        }
    }
    Ok(count)
}

#[tauri::command]
async fn clear_license(state: State<'_, TertautPluginState>) -> Result<(), PluginError> {
    if state.lease_path.exists() {
        std::fs::remove_file(&state.lease_path)?;
    }
    *state.cached_lease.write().await = None;
    Ok(())
}

/// Initializes the `tertaut` Tauri v2 plugin with Ed25519 offline lease caching.
pub fn init<R: Runtime>(config: TertautPluginConfig) -> TauriPlugin<R> {
    Builder::<R>::new("tertaut")
        .invoke_handler(tauri::generate_handler![
            configure_client,
            get_device_hwid,
            activate_license,
            verify_cached_license,
            track_usage,
            sync_usage,
            clear_license,
        ])
        .setup(move |app: &AppHandle<R>, _api| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("tertaut"));
            app.manage(TertautPluginState::new(config.clone(), data_dir));
            Ok(())
        })
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use tertaut_sdk::tertaut_core::{
        Ed25519KeyPair, LeaseFormat, LicenseLeasePayload, LicenseType, sign_lease,
    };
    use uuid::Uuid;

    #[tokio::test]
    async fn plugin_state_persists_and_verifies_offline_lease() {
        let tmp = tempfile::tempdir().unwrap();
        let kp = Ed25519KeyPair::generate();
        let state = TertautPluginState::new(
            TertautPluginConfig {
                server_url: "https://api.tertaut.com".into(),
                product_id: "app_tauri_demo".into(),
                public_key_b64: kp.public_key_b64(),
                lease_filename: "lease.json".into(),
            },
            tmp.path(),
        );

        let initial = state.verify_cached_file().await.unwrap();
        assert!(!initial.active);

        let fp = state.client.read().await.fingerprint_current_device();
        let now = Utc::now();
        let payload = LicenseLeasePayload {
            lease_id: Uuid::now_v7(),
            license_id: Uuid::now_v7(),
            product_id: Uuid::now_v7(),
            tenant_id: "app_tauri_demo".into(),
            license_type: LicenseType::NodeLocked,
            hwid: Some(fp.primary_hash.clone()),
            domain: None,
            features: vec!["pro".into(), "ai_export".into()],
            entitlements: serde_json::json!({ "pro": true, "seats": 1 }),
            issued_at: now,
            expires_at: Some(now + Duration::days(30)),
            maintenance_expires_at: None,
            grace_period_days: 7,
            last_verified_at: now,
        };
        let signed = sign_lease(kp.signing_key(), &payload, LeaseFormat::MessagePack).unwrap();

        let status = state.verify_and_store_lease(&signed, true).await.unwrap();
        assert!(status.active);
        assert_eq!(status.features, vec!["pro", "ai_export"]);
        assert!(state.lease_path.exists());

        let reloaded = state.verify_cached_file().await.unwrap();
        assert!(reloaded.active);
        assert_eq!(reloaded.license_id, Some(payload.license_id.to_string()));

        let queued = state.enqueue_usage("exports".into(), 1).await.unwrap();
        assert_eq!(queued, 1);
    }
}
