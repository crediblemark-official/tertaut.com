package tertaut

/*
#cgo CFLAGS: -I${SRCDIR}/../../crates/tertaut-ffi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libtertaut_ffi.a -lpthread -ldl -lm
#include <stdlib.h>
#include "tertaut.h"
*/
import "C"
import "unsafe"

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
