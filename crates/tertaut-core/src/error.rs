use thiserror::Error;

#[derive(Debug, Error)]
pub enum TertautCoreError {
    #[error("invalid Ed25519 signature")]
    InvalidSignature,

    #[error("invalid key format: {0}")]
    InvalidKeyFormat(String),

    #[error("invalid lease encoding: {0}")]
    InvalidEncoding(String),

    #[error("license lease has expired")]
    ExpiredLease,

    #[error("offline grace period exceeded")]
    GracePeriodExceeded,

    #[error("hardware ID mismatch")]
    HwidMismatch,

    #[error("domain binding mismatch")]
    DomainMismatch,

    #[error("system clock rollback detected")]
    ClockTampered,

    #[error("invalid air-gapped challenge: {0}")]
    InvalidChallenge(String),
}
