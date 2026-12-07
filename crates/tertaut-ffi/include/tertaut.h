#ifndef TERTAUT_FFI_H
#define TERTAUT_FFI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Computes the deterministic device HWID string ("hwid_...") for the given product_id.
 * Caller must free the returned string with tertaut_free_string().
 */
char* tertaut_fingerprint_current_device(const char* product_id);

/**
 * Verifies a SignedLicenseLease JSON string offline using a base64 Ed25519 public key.
 * Returns a newly allocated JSON string:
 *   {"valid":true,"inGracePeriod":false,"payload":{...}}
 * or on error:
 *   {"valid":false,"inGracePeriod":false,"error":"..."}
 * Caller must free the returned string with tertaut_free_string().
 */
char* tertaut_verify_lease_offline_json(
    const char* signed_lease_json,
    const char* public_key_b64,
    const char* current_hwid,
    const char* current_domain
);

/**
 * Frees a string allocated by tertaut-ffi.
 */
void tertaut_free_string(char* ptr);

#ifdef __cplusplus
}
#endif

#endif /* TERTAUT_FFI_H */
