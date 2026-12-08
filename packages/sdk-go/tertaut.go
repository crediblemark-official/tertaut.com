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
	"net/url"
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

// GetCustomerInfo fetches the Customer 360 entitlement profile via /v1/customers/{emailOrId}/entitlements.
func GetCustomerInfo(baseURL, apiKey, emailOrID string) (string, error) {
	endpoint := strings.TrimRight(baseURL, "/") + "/v1/customers/" + url.PathEscape(strings.TrimSpace(emailOrID)) + "/entitlements"
	req, err := http.NewRequest(http.MethodGet, endpoint, nil)
	if err != nil {
		return "", err
	}
	req.Header.Set("x-tertaut-api-key", strings.TrimSpace(apiKey))
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		return "", err
	}
	defer resp.Body.Close()
	body, err := io.ReadAll(resp.Body)
	if err != nil {
		return "", err
	}
	if resp.StatusCode >= 400 {
		return "", fmt.Errorf("tertaut customer error (%d): %s", resp.StatusCode, string(body))
	}
	return string(body), nil
}

// IsEntitlementActive checks whether an entitlement key is ACTIVE or GRACE_PERIOD in a Customer 360 JSON response.
func IsEntitlementActive(customerInfoJSON, entitlementKey string) (bool, error) {
	var parsed struct {
		Entitlements []struct {
			Key    string `json:"key"`
			Status string `json:"status"`
		} `json:"entitlements"`
	}
	if err := json.Unmarshal([]byte(customerInfoJSON), &parsed); err != nil {
		return false, err
	}
	target := strings.TrimSpace(entitlementKey)
	for _, e := range parsed.Entitlements {
		if strings.EqualFold(strings.TrimSpace(e.Key), target) &&
			(e.Status == "ACTIVE" || e.Status == "GRACE_PERIOD") {
			return true, nil
		}
	}
	return false, nil
}

// HasEntitlement fetches Customer 360 info and checks whether entitlementKey is active.
func HasEntitlement(baseURL, apiKey, emailOrID, entitlementKey string) (bool, error) {
	raw, err := GetCustomerInfo(baseURL, apiKey, emailOrID)
	if err != nil {
		return false, err
	}
	return IsEntitlementActive(raw, entitlementKey)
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

// GetCustomerInfo fetches the Customer 360 entitlement profile via /v1/customers/{emailOrId}/entitlements.
func GetCustomerInfo(baseURL, apiKey, emailOrID string) (string, error) {
	endpoint := strings.TrimRight(baseURL, "/") + "/v1/customers/" + url.PathEscape(strings.TrimSpace(emailOrID)) + "/entitlements"
	req, err := http.NewRequest(http.MethodGet, endpoint, nil)
	if err != nil {
		return "", err
	}
	req.Header.Set("x-tertaut-api-key", strings.TrimSpace(apiKey))
	resp, err := http.DefaultClient.Do(req)
	if err != nil {
		return "", err
	}
	defer resp.Body.Close()
	body, err := io.ReadAll(resp.Body)
	if err != nil {
		return "", err
	}
	if resp.StatusCode >= 400 {
		return "", fmt.Errorf("tertaut customer error (%d): %s", resp.StatusCode, string(body))
	}
	return string(body), nil
}

// IsEntitlementActive checks whether an entitlement key is ACTIVE or GRACE_PERIOD in a Customer 360 JSON response.
func IsEntitlementActive(customerInfoJSON, entitlementKey string) (bool, error) {
	var parsed struct {
		Entitlements []struct {
			Key    string `json:"key"`
			Status string `json:"status"`
		} `json:"entitlements"`
	}
	if err := json.Unmarshal([]byte(customerInfoJSON), &parsed); err != nil {
		return false, err
	}
	target := strings.TrimSpace(entitlementKey)
	for _, e := range parsed.Entitlements {
		if strings.EqualFold(strings.TrimSpace(e.Key), target) &&
			(e.Status == "ACTIVE" || e.Status == "GRACE_PERIOD") {
			return true, nil
		}
	}
	return false, nil
}

// HasEntitlement fetches Customer 360 info and checks whether entitlementKey is active.
func HasEntitlement(baseURL, apiKey, emailOrID, entitlementKey string) (bool, error) {
	raw, err := GetCustomerInfo(baseURL, apiKey, emailOrID)
	if err != nil {
		return false, err
	}
	return IsEntitlementActive(raw, entitlementKey)
}
