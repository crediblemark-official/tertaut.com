use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256, Sha512};

use crate::error::AppError;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BillingProvider {
    Mayar,
    Xendit,
    Midtrans,
    Stripe,
    Polar,
    Paddle,
    Creem,
}

impl BillingProvider {
    pub fn parse(raw: &str) -> Result<Self, AppError> {
        match raw.to_ascii_lowercase().as_str() {
            "mayar" => Ok(Self::Mayar),
            "xendit" => Ok(Self::Xendit),
            "midtrans" => Ok(Self::Midtrans),
            "stripe" => Ok(Self::Stripe),
            "polar" => Ok(Self::Polar),
            "paddle" => Ok(Self::Paddle),
            "creem" => Ok(Self::Creem),
            _ => Err(AppError::BadRequest(format!(
                "unsupported billing provider: {raw}"
            ))),
        }
    }

    pub fn track(self) -> &'static str {
        match self {
            Self::Mayar | Self::Xendit | Self::Midtrans => "local_id",
            Self::Stripe | Self::Polar | Self::Paddle | Self::Creem => "global",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mayar => "mayar",
            Self::Xendit => "xendit",
            Self::Midtrans => "midtrans",
            Self::Stripe => "stripe",
            Self::Polar => "polar",
            Self::Paddle => "paddle",
            Self::Creem => "creem",
        }
    }
}

pub fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn verify_hmac_sha256_hex(secret: &str, body: &[u8], signature_hex: &str) -> bool {
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    let clean = signature_hex
        .trim()
        .strip_prefix("sha256=")
        .unwrap_or(signature_hex.trim());
    let Ok(sig_bytes) = hex::decode(clean) else {
        return false;
    };
    mac.verify_slice(&sig_bytes).is_ok()
}

const WEBHOOK_REPLAY_TOLERANCE_SECS: i64 = 300;

fn is_fresh_webhook_timestamp(raw_ts: &str) -> bool {
    let Ok(ts) = raw_ts.trim().parse::<i64>() else {
        return false;
    };
    let now = chrono::Utc::now().timestamp();
    (now - ts).abs() <= WEBHOOK_REPLAY_TOLERANCE_SECS
}

pub fn verify_stripe_signature(secret: &str, body: &[u8], header_val: &str) -> bool {
    let (mut timestamp, mut v1_sig) = (None, None);
    for part in header_val.split(',') {
        let mut kv = part.splitn(2, '=');
        if let (Some(k), Some(v)) = (kv.next(), kv.next()) {
            match k.trim() {
                "t" => timestamp = Some(v.trim()),
                "v1" => v1_sig = Some(v.trim()),
                _ => {}
            }
        }
    }
    let (Some(ts), Some(sig)) = (timestamp, v1_sig) else {
        return false;
    };
    if !is_fresh_webhook_timestamp(ts) {
        return false;
    }
    let mut signed_payload = Vec::with_capacity(ts.len() + 1 + body.len());
    signed_payload.extend_from_slice(ts.as_bytes());
    signed_payload.push(b'.');
    signed_payload.extend_from_slice(body);
    verify_hmac_sha256_hex(secret, &signed_payload, sig)
}

pub fn verify_midtrans_signature(secret: &str, payload: &Value) -> bool {
    let order_id = payload
        .get("order_id")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let status_code = payload
        .get("status_code")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let gross_amount = payload
        .get("gross_amount")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let signature_key = payload
        .get("signature_key")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if order_id.is_empty() || signature_key.is_empty() {
        return false;
    }
    let raw = format!("{order_id}{status_code}{gross_amount}{secret}");
    let expected = hex::encode(Sha512::digest(raw.as_bytes()));
    constant_time_eq(
        expected.as_bytes(),
        signature_key.trim().to_ascii_lowercase().as_bytes(),
    )
}

pub fn verify_paddle_signature(secret: &str, body: &[u8], header_val: &str) -> bool {
    let (mut timestamp, mut h1_sig) = (None, None);
    for part in header_val.split(';') {
        let mut kv = part.splitn(2, '=');
        if let (Some(k), Some(v)) = (kv.next(), kv.next()) {
            match k.trim() {
                "ts" => timestamp = Some(v.trim()),
                "h1" => h1_sig = Some(v.trim()),
                _ => {}
            }
        }
    }
    let (Some(ts), Some(sig)) = (timestamp, h1_sig) else {
        return false;
    };
    if !is_fresh_webhook_timestamp(ts) {
        return false;
    }
    let mut signed_payload = Vec::with_capacity(ts.len() + 1 + body.len());
    signed_payload.extend_from_slice(ts.as_bytes());
    signed_payload.push(b':');
    signed_payload.extend_from_slice(body);
    verify_hmac_sha256_hex(secret, &signed_payload, sig)
}

pub fn verify_polar_signature(secret: &str, headers: &axum::http::HeaderMap, body: &[u8]) -> bool {
    if let (Some(wh_id), Some(wh_ts), Some(wh_sig)) = (
        headers.get("webhook-id").and_then(|v| v.to_str().ok()),
        headers
            .get("webhook-timestamp")
            .and_then(|v| v.to_str().ok()),
        headers
            .get("webhook-signature")
            .and_then(|v| v.to_str().ok()),
    ) {
        let key_bytes = secret
            .strip_prefix("whsec_")
            .and_then(|b64| B64.decode(b64).ok())
            .unwrap_or_else(|| secret.as_bytes().to_vec());

        if let Ok(mut mac) = HmacSha256::new_from_slice(&key_bytes) {
            let mut signed = Vec::with_capacity(wh_id.len() + wh_ts.len() + body.len() + 2);
            signed.extend_from_slice(wh_id.trim().as_bytes());
            signed.push(b'.');
            signed.extend_from_slice(wh_ts.trim().as_bytes());
            signed.push(b'.');
            signed.extend_from_slice(body);
            mac.update(&signed);
            let expected_b64 = B64.encode(mac.finalize().into_bytes());
            for sig_part in wh_sig.split_whitespace() {
                if let Some(sig_val) = sig_part.strip_prefix("v1,") {
                    if constant_time_eq(expected_b64.as_bytes(), sig_val.trim().as_bytes()) {
                        return true;
                    }
                }
            }
        }
    }

    headers
        .get("polar-signature")
        .or_else(|| headers.get("webhook-signature"))
        .and_then(|v| v.to_str().ok())
        .map(|sig| verify_hmac_sha256_hex(secret, body, sig))
        .unwrap_or(false)
}

pub fn verify_provider_webhook_signature(
    provider: BillingProvider,
    secret: &str,
    headers: &axum::http::HeaderMap,
    body: &[u8],
    payload: &Value,
) -> bool {
    if secret.trim().is_empty() {
        return false;
    }

    if let Some(sig) = headers
        .get("x-tertaut-signature")
        .or_else(|| headers.get("x-webhook-signature"))
        .and_then(|v| v.to_str().ok())
    {
        if verify_hmac_sha256_hex(secret, body, sig) {
            return true;
        }
    }

    match provider {
        BillingProvider::Mayar => headers
            .get("x-callback-token")
            .or_else(|| headers.get("x-mayar-signature"))
            .and_then(|v| v.to_str().ok())
            .map(|tok| {
                constant_time_eq(tok.trim().as_bytes(), secret.as_bytes())
                    || verify_hmac_sha256_hex(secret, body, tok)
            })
            .unwrap_or(false),
        BillingProvider::Xendit => headers
            .get("x-callback-token")
            .and_then(|v| v.to_str().ok())
            .map(|tok| constant_time_eq(tok.trim().as_bytes(), secret.as_bytes()))
            .unwrap_or(false),
        BillingProvider::Stripe => headers
            .get("stripe-signature")
            .and_then(|v| v.to_str().ok())
            .map(|hdr| verify_stripe_signature(secret, body, hdr))
            .unwrap_or(false),
        BillingProvider::Midtrans => verify_midtrans_signature(secret, payload),
        BillingProvider::Polar => verify_polar_signature(secret, headers, body),
        BillingProvider::Paddle => headers
            .get("paddle-signature")
            .and_then(|v| v.to_str().ok())
            .map(|hdr| verify_paddle_signature(secret, body, hdr))
            .unwrap_or(false),
        BillingProvider::Creem => headers
            .get("creem-signature")
            .and_then(|v| v.to_str().ok())
            .map(|sig| verify_hmac_sha256_hex(secret, body, sig))
            .unwrap_or(false),
    }
}
