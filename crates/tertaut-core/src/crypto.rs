use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use ed25519_dalek::{
    Signature, Signer, SigningKey, Verifier, VerifyingKey,
    pkcs8::{DecodePrivateKey, EncodePrivateKey, spki::EncodePublicKey},
};
use rand::rngs::OsRng;

use crate::error::TertautCoreError;

#[derive(Clone)]
pub struct Ed25519KeyPair {
    signing_key: SigningKey,
}

impl Ed25519KeyPair {
    pub fn generate() -> Self {
        let signing_key = SigningKey::generate(&mut OsRng);
        Self { signing_key }
    }

    pub fn from_pkcs8_pem(pem: &str) -> Result<Self, TertautCoreError> {
        let signing_key = SigningKey::from_pkcs8_pem(pem)
            .map_err(|e| TertautCoreError::InvalidKeyFormat(e.to_string()))?;
        Ok(Self { signing_key })
    }

    pub fn to_pkcs8_pem(&self) -> Result<String, TertautCoreError> {
        self.signing_key
            .to_pkcs8_pem(ed25519_dalek::pkcs8::spki::der::pem::LineEnding::LF)
            .map(|z| z.to_string())
            .map_err(|e| TertautCoreError::InvalidKeyFormat(e.to_string()))
    }

    pub fn public_key_pem(&self) -> Result<String, TertautCoreError> {
        self.signing_key
            .verifying_key()
            .to_public_key_pem(ed25519_dalek::pkcs8::spki::der::pem::LineEnding::LF)
            .map_err(|e| TertautCoreError::InvalidKeyFormat(e.to_string()))
    }

    pub fn public_key_b64(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.signing_key.verifying_key().as_bytes())
    }

    pub fn signing_key(&self) -> &SigningKey {
        &self.signing_key
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        self.signing_key.verifying_key()
    }
}

pub fn verifying_key_from_b64(b64: &str) -> Result<VerifyingKey, TertautCoreError> {
    let bytes = URL_SAFE_NO_PAD
        .decode(b64.trim())
        .map_err(|e| TertautCoreError::InvalidKeyFormat(e.to_string()))?;
    let arr: [u8; 32] = bytes
        .try_into()
        .map_err(|_| TertautCoreError::InvalidKeyFormat("expected 32-byte Ed25519 public key".into()))?;
    VerifyingKey::from_bytes(&arr)
        .map_err(|e| TertautCoreError::InvalidKeyFormat(e.to_string()))
}

pub fn sign_bytes(signing_key: &SigningKey, payload: &[u8]) -> String {
    let sig: Signature = signing_key.sign(payload);
    URL_SAFE_NO_PAD.encode(sig.to_bytes())
}

pub fn verify_bytes(
    verifying_key: &VerifyingKey,
    payload: &[u8],
    signature_b64: &str,
) -> Result<(), TertautCoreError> {
    let sig_bytes = URL_SAFE_NO_PAD
        .decode(signature_b64.trim())
        .map_err(|_| TertautCoreError::InvalidSignature)?;
    let sig = Signature::from_slice(&sig_bytes).map_err(|_| TertautCoreError::InvalidSignature)?;
    verifying_key
        .verify(payload, &sig)
        .map_err(|_| TertautCoreError::InvalidSignature)
}
