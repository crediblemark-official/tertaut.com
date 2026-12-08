package tertaut

/*
#cgo CFLAGS: -I${SRCDIR}/../../crates/tertaut-ffi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libtertaut_ffi.a -lpthread -ldl -lm
#include <stdlib.h>
#include "tertaut.h"
*/
import "C"
import (
	"bytes"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"strings"
	"unsafe"
)

// FingerprintCurrentDevice computes the deterministic device HWID bound to productID.
func FingerprintCurrentDevice(productID string) string {
	cPid := C.CString(productID)
	defer C.free(unsafe.Pointer(cPid))

	res := C.tertaut_fingerprint_current_device(cPid)
	defer C.tertaut_free_string(res)
	return C.GoString(res)
}

// VerifyLeaseOfflineJSON verifies a SignedLicenseLease JSON payload using a base64 Ed25519 public key.
func VerifyLeaseOfflineJSON(signedLeaseJSON, publicKeyB64, currentHwid, currentDomain string) string {
	cLease := C.CString(signedLeaseJSON)
	defer C.free(unsafe.Pointer(cLease))
	cPub := C.CString(publicKeyB64)
	defer C.free(unsafe.Pointer(cPub))
	cHwid := C.CString(currentHwid)
	defer C.free(unsafe.Pointer(cHwid))
	cDom := C.CString(currentDomain)
	defer C.free(unsafe.Pointer(cDom))

	res := C.tertaut_verify_lease_offline_json(cLease, cPub, cHwid, cDom)
	defer C.tertaut_free_string(res)
	return C.GoString(res)
}

// ActivateLicense activates a license key online via /v1/licenses/activate using stdlib net/http.
func ActivateLicense(baseURL, licenseKey, hwidHash, deviceName string) (string, error) {
	payload, err := json.Marshal(map[string]string{
		"licenseKey": licenseKey,
		"hwidHash":   hwidHash,
		"deviceName": deviceName,
		"format":     "json",
	})
	if err != nil {
		return "", err
	}
	endpoint := strings.TrimRight(baseURL, "/") + "/v1/licenses/activate"
	resp, err := http.Post(endpoint, "application/json", bytes.NewReader(payload))
	if err != nil {
		return "", err
	}
	defer resp.Body.Close()
	body, err := io.ReadAll(resp.Body)
	if err != nil {
		return "", err
	}
	if resp.StatusCode >= 400 {
		return "", fmt.Errorf("tertaut activate error (%d): %s", resp.StatusCode, string(body))
	}
	return string(body), nil
}

// SyncMetering sends local-first usage metering events to /v1/metering/sync.
func SyncMetering(baseURL string, batchPayload any) (string, error) {
	payload, err := json.Marshal(batchPayload)
	if err != nil {
		return "", err
	}
	endpoint := strings.TrimRight(baseURL, "/") + "/v1/metering/sync"
	resp, err := http.Post(endpoint, "application/json", bytes.NewReader(payload))
	if err != nil {
		return "", err
	}
	defer resp.Body.Close()
	body, err := io.ReadAll(resp.Body)
	if err != nil {
		return "", err
	}
	if resp.StatusCode >= 400 {
		return "", fmt.Errorf("tertaut metering error (%d): %s", resp.StatusCode, string(body))
	}
	return string(body), nil
}
