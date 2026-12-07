import CTertautFFI
import Foundation

public final class TertautClient {
    public let productId: String
    public let publicKeyB64: String

    public init(productId: String, publicKeyB64: String) {
        self.productId = productId
        self.publicKeyB64 = publicKeyB64
    }

    public func fingerprintCurrentDevice() -> String {
        guard let ptr = tertaut_fingerprint_current_device(productId) else { return "" }
        defer { tertaut_free_string(ptr) }
        return String(cString: ptr)
    }

    public func verifyLeaseOfflineJSON(
        _ signedLeaseJSON: String,
        currentHwid: String? = nil,
        currentDomain: String? = nil
    ) -> String {
        guard let ptr = tertaut_verify_lease_offline_json(
            signedLeaseJSON,
            publicKeyB64,
            currentHwid,
            currentDomain
        ) else {
            return "{\"valid\":false,\"error\":\"FFI_NULL\"}"
        }
        defer { tertaut_free_string(ptr) }
        return String(cString: ptr)
    }
}
