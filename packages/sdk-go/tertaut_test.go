package tertaut

import (
	"strings"
	"testing"
)

func TestFingerprintAndVerifyInvalidLease(t *testing.T) {
	hwid1 := FingerprintCurrentDevice("app_go_cli")
	hwid2 := FingerprintCurrentDevice("app_go_cli")

	if !strings.HasPrefix(hwid1, "hwid_") {
		t.Fatalf("expected hwid_ prefix, got %q", hwid1)
	}
	if hwid1 != hwid2 {
		t.Fatalf("expected deterministic HWID, got %q != %q", hwid1, hwid2)
	}

	res := VerifyLeaseOfflineJSON(
		`{"format":"json","payload_b64":"e30=","signature_b64":"AA=="}`,
		"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
		hwid1,
		"",
	)
	if !strings.Contains(res, `"valid":false`) {
		t.Fatalf("expected valid:false for invalid signature, got %s", res)
	}
}

func TestIsEntitlementActive(t *testing.T) {
	payload := `{"entitlements":[{"key":"pro_features","status":"ACTIVE"},{"key":"old","status":"REVOKED"}]}`
	ok, err := IsEntitlementActive(payload, "PRO_FEATURES")
	if err != nil || !ok {
		t.Fatalf("expected true, got ok=%v err=%v", ok, err)
	}
	ok2, err := IsEntitlementActive(payload, "old")
	if err != nil || ok2 {
		t.Fatalf("expected false for REVOKED, got ok=%v err=%v", ok2, err)
	}
}
