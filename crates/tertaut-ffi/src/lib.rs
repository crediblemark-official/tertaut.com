use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use chrono::Utc;
use serde_json::json;
use tertaut_core::{
    OfflineVerifyContext, SignedLicenseLease, collect_hardware_signals, compute_hwid_fingerprint,
    compute_portable_hwid, decode_verified_payload, verify_lease_offline, verifying_key_from_b64,
};

fn cstr_to_opt(ptr: *const c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    let s = unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .trim()
        .to_string();
    if s.is_empty() { None } else { Some(s) }
}

fn into_raw_cstr(s: String) -> *mut c_char {
    CString::new(s)
        .unwrap_or_else(|_| CString::new("{\"valid\":false,\"error\":\"NUL_BYTE\"}").unwrap())
        .into_raw()
}

/// Computes the deterministic cross-SDK portable device HWID ("hwid_...") for `product_id`.
#[unsafe(no_mangle)]
pub extern "C" fn tertaut_fingerprint_current_device(product_id: *const c_char) -> *mut c_char {
    let pid = cstr_to_opt(product_id).unwrap_or_else(|| "default".to_string());
    let signals = collect_hardware_signals();
    let hwid = compute_portable_hwid(
        &pid,
        &signals.os_family,
        signals.machine_id.as_deref().unwrap_or(""),
    );
    into_raw_cstr(hwid)
}

/// Verifies a `SignedLicenseLease` JSON string offline using a raw 32-byte Ed25519 public key (base64).
#[unsafe(no_mangle)]
pub extern "C" fn tertaut_verify_lease_offline_json(
    signed_lease_json: *const c_char,
    public_key_b64: *const c_char,
    current_hwid: *const c_char,
    current_domain: *const c_char,
) -> *mut c_char {
    let result = (|| -> Result<serde_json::Value, String> {
        let lease_str = cstr_to_opt(signed_lease_json).ok_or("MISSING_LEASE_JSON")?;
        let pub_b64 = cstr_to_opt(public_key_b64).ok_or("MISSING_PUBLIC_KEY")?;

        let lease: SignedLicenseLease =
            serde_json::from_str(&lease_str).map_err(|e| format!("INVALID_LEASE_JSON:{e}"))?;
        let vk = verifying_key_from_b64(&pub_b64).map_err(|e| format!("INVALID_PUBLIC_KEY:{e}"))?;

        let cur_hwid = cstr_to_opt(current_hwid);
        let cur_domain = cstr_to_opt(current_domain);
        let verified = match verify_lease_offline(
            &vk,
            &lease,
            &OfflineVerifyContext {
                now: Utc::now(),
                current_hwid: cur_hwid.clone(),
                current_domain: cur_domain.clone(),
                last_known_clock: None,
                app_build_date: None,
            },
        ) {
            Ok(v) => v,
            Err(primary_err) => {
                // Transition fallback: if caller passed portable SHA-256 HWID for this device,
                // also accept pre-v3.0.1 BLAKE3 HWID leases on the same machine.
                let decoded =
                    decode_verified_payload(&vk, &lease).map_err(|_| primary_err.to_string())?;
                let signals = collect_hardware_signals();
                let portable_hwid = compute_portable_hwid(
                    &decoded.tenant_id,
                    &signals.os_family,
                    signals.machine_id.as_deref().unwrap_or(""),
                );
                if cur_hwid.as_deref() == Some(portable_hwid.as_str()) {
                    let legacy_hwid =
                        compute_hwid_fingerprint(&signals, &decoded.tenant_id).primary_hash;
                    verify_lease_offline(
                        &vk,
                        &lease,
                        &OfflineVerifyContext {
                            now: Utc::now(),
                            current_hwid: Some(legacy_hwid),
                            current_domain: cur_domain,
                            last_known_clock: None,
                            app_build_date: None,
                        },
                    )
                    .map_err(|_| primary_err.to_string())?
                } else {
                    return Err(primary_err.to_string());
                }
            }
        };

        Ok(json!({
            "valid": true,
            "inGracePeriod": verified.in_grace_period,
            "payload": verified.payload,
        }))
    })();

    let json_out = match result {
        Ok(val) => val.to_string(),
        Err(err) => json!({
            "valid": false,
            "inGracePeriod": false,
            "error": err,
        })
        .to_string(),
    };

    into_raw_cstr(json_out)
}

/// Frees a C string allocated by `tertaut-ffi`.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
#[unsafe(no_mangle)]
pub extern "C" fn tertaut_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe {
            let _ = CString::from_raw(ptr);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use tertaut_core::{Ed25519KeyPair, LeaseFormat, LicenseLeasePayload, LicenseType, sign_lease};
    use uuid::Uuid;

    #[test]
    fn ffi_verifies_lease_and_computes_hwid() {
        let pid = CString::new("app_cpp_vst").unwrap();
        let hwid_ptr = tertaut_fingerprint_current_device(pid.as_ptr());
        let hwid = unsafe { CStr::from_ptr(hwid_ptr) }
            .to_str()
            .unwrap()
            .to_string();
        tertaut_free_string(hwid_ptr);
        assert!(hwid.starts_with("hwid_"));

        let kp = Ed25519KeyPair::generate();
        let now = Utc::now();
        let payload = LicenseLeasePayload {
            lease_id: Uuid::now_v7(),
            license_id: Uuid::now_v7(),
            product_id: Uuid::now_v7(),
            tenant_id: "app_cpp_vst".into(),
            license_type: LicenseType::NodeLocked,
            hwid: Some(hwid.clone()),
            domain: None,
            features: vec!["vst3".into()],
            entitlements: json!({ "vst3": true }),
            issued_at: now,
            expires_at: Some(now + Duration::days(30)),
            maintenance_expires_at: None,
            grace_period_days: 7,
            last_verified_at: now,
        };
        let signed = sign_lease(kp.signing_key(), &payload, LeaseFormat::MessagePack).unwrap();
        let lease_c = CString::new(serde_json::to_string(&signed).unwrap()).unwrap();
        let pub_c = CString::new(kp.public_key_b64()).unwrap();
        let hwid_c = CString::new(hwid).unwrap();

        let out_ptr = tertaut_verify_lease_offline_json(
            lease_c.as_ptr(),
            pub_c.as_ptr(),
            hwid_c.as_ptr(),
            std::ptr::null(),
        );
        let out_str = unsafe { CStr::from_ptr(out_ptr) }
            .to_str()
            .unwrap()
            .to_string();
        tertaut_free_string(out_ptr);

        let parsed: serde_json::Value = serde_json::from_str(&out_str).unwrap();
        assert_eq!(parsed["valid"], true);
        assert_eq!(parsed["inGracePeriod"], false);
    }
}
