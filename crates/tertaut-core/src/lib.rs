pub mod airgap;
pub mod crypto;
pub mod error;
pub mod hwid;
pub mod lease;
pub mod metering;

pub use airgap::{AirGapChallenge, AirGapResponse};
pub use crypto::{Ed25519KeyPair, sign_bytes, verify_bytes, verifying_key_from_b64};
pub use error::TertautCoreError;
pub use hwid::{
    HardwareSignals, HwidFingerprint, VmDetectionResult, collect_hardware_signals,
    compute_hwid_fingerprint, compute_portable_hwid, detect_virtual_machine, verify_hwid_match,
};
pub use lease::{
    LeaseFormat, LicenseLeasePayload, LicenseType, OfflineVerifyContext, SignedLicenseLease,
    VerifiedLease, decode_verified_payload, sign_lease, verify_lease_offline,
};
pub use metering::{UsageMeterBatch, UsageMeterEvent};

pub fn core_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{Duration, Utc};
    use uuid::Uuid;

    fn sample_payload(now: chrono::DateTime<Utc>, hwid: Option<String>) -> LicenseLeasePayload {
        LicenseLeasePayload {
            lease_id: Uuid::new_v4(),
            license_id: Uuid::new_v4(),
            product_id: Uuid::new_v4(),
            tenant_id: "tenant_demo".into(),
            license_type: LicenseType::NodeLocked,
            hwid,
            domain: None,
            features: vec!["pro_export".into(), "ai_inference".into()],
            entitlements: serde_json::json!({ "max_seats": 3, "ai_tokens": 100000 }),
            issued_at: now,
            expires_at: Some(now + Duration::days(30)),
            maintenance_expires_at: None,
            grace_period_days: 7,
            last_verified_at: now,
        }
    }

    #[test]
    fn ed25519_sign_and_verify_json_and_msgpack() {
        let kp = Ed25519KeyPair::generate();
        let vk = verifying_key_from_b64(&kp.public_key_b64()).unwrap();
        let now = Utc::now();
        let payload = sample_payload(now, Some("hwid_abc123".into()));

        for fmt in [LeaseFormat::Json, LeaseFormat::MessagePack] {
            let signed = sign_lease(kp.signing_key(), &payload, fmt).unwrap();
            let verified = verify_lease_offline(
                &vk,
                &signed,
                &OfflineVerifyContext {
                    now,
                    current_hwid: Some("hwid_abc123".into()),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(verified.payload.license_id, payload.license_id);
            assert!(!verified.in_grace_period);
        }
    }

    #[test]
    fn rejects_tampered_payload_or_wrong_hwid() {
        let kp = Ed25519KeyPair::generate();
        let vk = kp.verifying_key();
        let now = Utc::now();
        let payload = sample_payload(now, Some("hwid_expected".into()));
        let mut signed = sign_lease(kp.signing_key(), &payload, LeaseFormat::Json).unwrap();

        // Wrong HWID
        let err = verify_lease_offline(
            &vk,
            &signed,
            &OfflineVerifyContext {
                now,
                current_hwid: Some("hwid_other".into()),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(err, TertautCoreError::HwidMismatch));

        // Tampered signature
        signed.signature_b64 = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".into();
        let err = verify_lease_offline(&vk, &signed, &OfflineVerifyContext::default()).unwrap_err();
        assert!(matches!(err, TertautCoreError::InvalidSignature));
    }

    #[test]
    fn handles_grace_period_and_expiry() {
        let kp = Ed25519KeyPair::generate();
        let now = Utc::now();
        let payload = sample_payload(now, None);
        let signed = sign_lease(kp.signing_key(), &payload, LeaseFormat::MessagePack).unwrap();

        // Within grace period (day 33, expires_at=30, grace=7)
        let verified = verify_lease_offline(
            &kp.verifying_key(),
            &signed,
            &OfflineVerifyContext {
                now: now + Duration::days(33),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(verified.in_grace_period);

        // Past grace period (day 40)
        let err = verify_lease_offline(
            &kp.verifying_key(),
            &signed,
            &OfflineVerifyContext {
                now: now + Duration::days(40),
                ..Default::default()
            },
        )
        .unwrap_err();
        assert!(matches!(err, TertautCoreError::ExpiredLease));
    }

    #[test]
    fn hwid_tolerates_single_component_drift() {
        let base = HardwareSignals {
            motherboard_uuid: Some("MB-9988-AABB".into()),
            cpu_id: Some("CPU-ZEN4-001".into()),
            disk_serial: Some("NVME-001".into()),
            machine_id: Some("mid-123".into()),
            os_family: "linux".into(),
        };
        let fp_base = compute_hwid_fingerprint(&base, "prod_1");

        // Simulate OS reinstall changing machine_id, keeping MB/CPU/disk
        let upgraded = HardwareSignals {
            machine_id: Some("mid-reinstalled".into()),
            ..base
        };
        let fp_upgraded = compute_hwid_fingerprint(&upgraded, "prod_1");
        assert!(verify_hwid_match(
            &fp_base.primary_hash,
            &fp_base.component_hashes,
            &fp_upgraded
        ));
    }

    #[test]
    fn airgap_challenge_response_roundtrip() {
        let kp = Ed25519KeyPair::generate();
        let now = Utc::now();
        let challenge = AirGapChallenge {
            challenge_id: Uuid::new_v4(),
            product_id: Uuid::new_v4(),
            license_key: "TAUT-1234-ABCD".into(),
            hwid: "hwid_airgap".into(),
            nonce: "nonce_xyz".into(),
            created_at: now,
        };
        let req_tok = challenge.encode_token().unwrap();
        let decoded_req = AirGapChallenge::decode_token(&req_tok).unwrap();
        assert_eq!(decoded_req, challenge);

        let lease = sign_lease(
            kp.signing_key(),
            &sample_payload(now, Some("hwid_airgap".into())),
            LeaseFormat::MessagePack,
        )
        .unwrap();
        let resp = AirGapResponse {
            challenge_id: challenge.challenge_id,
            nonce: challenge.nonce,
            lease,
        };
        let res_tok = resp.encode_token().unwrap();
        let decoded_res = AirGapResponse::decode_token(&res_tok).unwrap();
        assert_eq!(decoded_res.challenge_id, challenge.challenge_id);
    }
}
