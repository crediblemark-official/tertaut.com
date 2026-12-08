#pragma once

#include <memory>
#include <stdexcept>
#include <string>
#include "tertaut.h"

#if defined(TERTAUT_WITH_CURL) || (defined(__has_include) && __has_include(<curl/curl.h>))
#include <curl/curl.h>
#define TERTAUT_HAS_CURL 1
#else
#define TERTAUT_HAS_CURL 0
#endif

namespace tertaut {

struct ScopedCStr {
    char* ptr = nullptr;
    explicit ScopedCStr(char* p) : ptr(p) {}
    ~ScopedCStr() {
        if (ptr != nullptr) {
            tertaut_free_string(ptr);
        }
    }
    ScopedCStr(const ScopedCStr&) = delete;
    ScopedCStr& operator=(const ScopedCStr&) = delete;

    std::string toString() const {
        return ptr ? std::string(ptr) : std::string();
    }
};

namespace detail {
inline std::string escapeJson(const std::string& s) {
    std::string out;
    out.reserve(s.size() + 8);
    for (char c : s) {
        switch (c) {
            case '"': out += "\\\""; break;
            case '\\': out += "\\\\"; break;
            case '\b': out += "\\b"; break;
            case '\f': out += "\\f"; break;
            case '\n': out += "\\n"; break;
            case '\r': out += "\\r"; break;
            case '\t': out += "\\t"; break;
            default: out.push_back(c); break;
        }
    }
    return out;
}

#if TERTAUT_HAS_CURL
inline size_t writeCallback(void* contents, size_t size, size_t nmemb, void* userp) {
    auto* str = static_cast<std::string*>(userp);
    str->append(static_cast<const char*>(contents), size * nmemb);
    return size * nmemb;
}

inline std::string postJson(const std::string& url, const std::string& body) {
    CURL* curl = curl_easy_init();
    if (!curl) {
        throw std::runtime_error("tertaut: failed to initialize libcurl");
    }
    std::string response;
    struct curl_slist* headers = nullptr;
    headers = curl_slist_append(headers, "Content-Type: application/json");
    curl_easy_setopt(curl, CURLOPT_URL, url.c_str());
    curl_easy_setopt(curl, CURLOPT_HTTPHEADER, headers);
    curl_easy_setopt(curl, CURLOPT_POSTFIELDS, body.c_str());
    curl_easy_setopt(curl, CURLOPT_FOLLOWLOCATION, 0L);
    curl_easy_setopt(curl, CURLOPT_TIMEOUT, 15L);
    curl_easy_setopt(curl, CURLOPT_WRITEFUNCTION, writeCallback);
    curl_easy_setopt(curl, CURLOPT_WRITEDATA, &response);

    CURLcode res = curl_easy_perform(curl);
    long httpCode = 0;
    curl_easy_getinfo(curl, CURLINFO_RESPONSE_CODE, &httpCode);
    curl_slist_free_all(headers);
    curl_easy_cleanup(curl);

    if (res != CURLE_OK) {
        throw std::runtime_error(std::string("tertaut: HTTP request failed: ") + curl_easy_strerror(res));
    }
    if (httpCode < 200 || httpCode >= 300) {
        throw std::runtime_error("tertaut: HTTP " + std::to_string(httpCode) + ": " + response);
    }
    return response;
}
inline std::string getJsonWithApiKey(const std::string& url, const std::string& apiKey) {
    CURL* curl = curl_easy_init();
    if (!curl) {
        throw std::runtime_error("tertaut: failed to initialize libcurl");
    }
    std::string response;
    struct curl_slist* headers = nullptr;
    std::string apiHdr = "x-tertaut-api-key: " + apiKey;
    headers = curl_slist_append(headers, apiHdr.c_str());
    curl_easy_setopt(curl, CURLOPT_URL, url.c_str());
    curl_easy_setopt(curl, CURLOPT_HTTPHEADER, headers);
    curl_easy_setopt(curl, CURLOPT_FOLLOWLOCATION, 0L);
    curl_easy_setopt(curl, CURLOPT_TIMEOUT, 15L);
    curl_easy_setopt(curl, CURLOPT_WRITEFUNCTION, writeCallback);
    curl_easy_setopt(curl, CURLOPT_WRITEDATA, &response);

    CURLcode res = curl_easy_perform(curl);
    long httpCode = 0;
    curl_easy_getinfo(curl, CURLINFO_RESPONSE_CODE, &httpCode);
    curl_slist_free_all(headers);
    curl_easy_cleanup(curl);

    if (res != CURLE_OK) {
        throw std::runtime_error(std::string("tertaut: HTTP request failed: ") + curl_easy_strerror(res));
    }
    if (httpCode < 200 || httpCode >= 300) {
        throw std::runtime_error("tertaut: HTTP " + std::to_string(httpCode) + ": " + response);
    }
    return response;
}
#endif
} // namespace detail

class Client {
public:
    Client(std::string productId, std::string publicKeyB64)
        : productId_(std::move(productId)), publicKeyB64_(std::move(publicKeyB64)) {}

    std::string fingerprintCurrentDevice() const {
        ScopedCStr res(tertaut_fingerprint_current_device(productId_.c_str()));
        return res.toString();
    }

    std::string verifyLeaseOfflineJson(
        const std::string& signedLeaseJson,
        const std::string& currentHwid = "",
        const std::string& currentDomain = ""
    ) const {
        ScopedCStr res(tertaut_verify_lease_offline_json(
            signedLeaseJson.c_str(),
            publicKeyB64_.c_str(),
            currentHwid.empty() ? nullptr : currentHwid.c_str(),
            currentDomain.empty() ? nullptr : currentDomain.c_str()
        ));
        return res.toString();
    }

#if TERTAUT_HAS_CURL
    std::string activate(
        const std::string& serverUrl,
        const std::string& licenseKey,
        const std::string& deviceName = "C++-Client",
        const std::string& hwidHash = ""
    ) const {
        std::string hwid = hwidHash.empty() ? fingerprintCurrentDevice() : hwidHash;
        std::string base = serverUrl;
        while (!base.empty() && base.back() == '/') base.pop_back();
        std::string payload = std::string("{\"licenseKey\":\"") + detail::escapeJson(licenseKey)
            + "\",\"hwidHash\":\"" + detail::escapeJson(hwid)
            + "\",\"deviceName\":\"" + detail::escapeJson(deviceName)
            + "\",\"format\":\"json\"}";
        return detail::postJson(base + "/v1/licenses/activate", payload);
    }

    std::string syncMetering(
        const std::string& serverUrl,
        const std::string& licenseKey,
        const std::string& eventsJsonArray
    ) const {
        std::string base = serverUrl;
        while (!base.empty() && base.back() == '/') base.pop_back();
        std::string payload = std::string("{\"licenseKey\":\"") + detail::escapeJson(licenseKey)
            + "\",\"events\":" + (eventsJsonArray.empty() ? "[]" : eventsJsonArray) + "}";
        return detail::postJson(base + "/v1/metering/sync", payload);
    }

    std::string getCustomerInfo(
        const std::string& serverUrl,
        const std::string& apiKey,
        const std::string& emailOrId
    ) const {
        std::string base = serverUrl;
        while (!base.empty() && base.back() == '/') base.pop_back();
        return detail::getJsonWithApiKey(base + "/v1/customers/" + emailOrId + "/entitlements", apiKey);
    }
#endif

private:
    std::string productId_;
    std::string publicKeyB64_;
};

} // namespace tertaut
