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

    public func activateLicense(
        baseURL: URL,
        licenseKey: String,
        hwidHash: String,
        deviceName: String = "macOS"
    ) async throws -> Data {
        var req = URLRequest(url: baseURL.appendingPathComponent("v1/licenses/activate"))
        req.httpMethod = "POST"
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        let body: [String: Any] = [
            "licenseKey": licenseKey,
            "hwidHash": hwidHash,
            "deviceName": deviceName,
            "format": "json"
        ]
        req.httpBody = try JSONSerialization.data(withJSONObject: body)
        let (data, resp) = try await URLSession.shared.data(for: req)
        if let httpResp = resp as? HTTPURLResponse, httpResp.statusCode >= 400 {
            throw NSError(domain: "TertautSDK", code: httpResp.statusCode, userInfo: [
                NSLocalizedDescriptionKey: String(data: data, encoding: .utf8) ?? "Activate error"
            ])
        }
        return data
    }

    public func syncMetering(baseURL: URL, batchJSON: Data) async throws -> Data {
        var req = URLRequest(url: baseURL.appendingPathComponent("v1/metering/sync"))
        req.httpMethod = "POST"
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        req.httpBody = batchJSON
        let (data, resp) = try await URLSession.shared.data(for: req)
        if let httpResp = resp as? HTTPURLResponse, httpResp.statusCode >= 400 {
            throw NSError(domain: "TertautSDK", code: httpResp.statusCode, userInfo: [
                NSLocalizedDescriptionKey: String(data: data, encoding: .utf8) ?? "Metering sync error"
            ])
        }
        return data
    }

    public func getCustomerInfo(baseURL: URL, apiKey: String, emailOrId: String) async throws -> Data {
        let encoded = emailOrId.trimmingCharacters(in: .whitespacesAndNewlines)
            .addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? emailOrId
        var req = URLRequest(url: baseURL.appendingPathComponent("v1/customers/\(encoded)/entitlements"))
        req.httpMethod = "GET"
        req.setValue(apiKey.trimmingCharacters(in: .whitespacesAndNewlines), forHTTPHeaderField: "x-tertaut-api-key")
        let (data, resp) = try await URLSession.shared.data(for: req)
        if let httpResp = resp as? HTTPURLResponse, httpResp.statusCode >= 400 {
            throw NSError(domain: "TertautSDK", code: httpResp.statusCode, userInfo: [
                NSLocalizedDescriptionKey: String(data: data, encoding: .utf8) ?? "Customer info error"
            ])
        }
        return data
    }

    public func hasEntitlement(baseURL: URL, apiKey: String, emailOrId: String, entitlementKey: String) async throws -> Bool {
        let data = try await getCustomerInfo(baseURL: baseURL, apiKey: apiKey, emailOrId: emailOrId)
        guard let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any],
              let list = obj["entitlements"] as? [[String: Any]] else {
            return false
        }
        let target = entitlementKey.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        return list.contains { item in
            let key = (item["key"] as? String ?? "").lowercased()
            let status = item["status"] as? String ?? ""
            return key == target && (status == "ACTIVE" || status == "GRACE_PERIOD")
        }
    }
}
