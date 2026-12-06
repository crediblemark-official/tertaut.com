use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{error::TertautCoreError, lease::SignedLicenseLease};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AirGapChallenge {
    pub challenge_id: Uuid,
    pub product_id: Uuid,
    pub license_key: String,
    pub hwid: String,
    pub nonce: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AirGapResponse {
    pub challenge_id: Uuid,
    pub nonce: String,
    pub lease: SignedLicenseLease,
}

impl AirGapChallenge {
    pub fn encode_token(&self) -> Result<String, TertautCoreError> {
        let bytes = serde_json::to_vec(self)
            .map_err(|e| TertautCoreError::InvalidChallenge(e.to_string()))?;
        Ok(format!("TAUT-REQ-{}", URL_SAFE_NO_PAD.encode(bytes)))
    }

    pub fn decode_token(token: &str) -> Result<Self, TertautCoreError> {
        let b64 = token
            .trim()
            .strip_prefix("TAUT-REQ-")
            .ok_or_else(|| TertautCoreError::InvalidChallenge("missing TAUT-REQ- prefix".into()))?;
        let bytes = URL_SAFE_NO_PAD
            .decode(b64)
            .map_err(|e| TertautCoreError::InvalidChallenge(e.to_string()))?;
        serde_json::from_slice(&bytes)
            .map_err(|e| TertautCoreError::InvalidChallenge(e.to_string()))
    }
}

impl AirGapResponse {
    pub fn encode_token(&self) -> Result<String, TertautCoreError> {
        let bytes = serde_json::to_vec(self)
            .map_err(|e| TertautCoreError::InvalidChallenge(e.to_string()))?;
        Ok(format!("TAUT-RES-{}", URL_SAFE_NO_PAD.encode(bytes)))
    }

    pub fn decode_token(token: &str) -> Result<Self, TertautCoreError> {
        let b64 = token
            .trim()
            .strip_prefix("TAUT-RES-")
            .ok_or_else(|| TertautCoreError::InvalidChallenge("missing TAUT-RES- prefix".into()))?;
        let bytes = URL_SAFE_NO_PAD
            .decode(b64)
            .map_err(|e| TertautCoreError::InvalidChallenge(e.to_string()))?;
        serde_json::from_slice(&bytes)
            .map_err(|e| TertautCoreError::InvalidChallenge(e.to_string()))
    }
}
