#pragma once

#include <memory>
#include <string>
#include "tertaut.h"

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

private:
    std::string productId_;
    std::string publicKeyB64_;
};

} // namespace tertaut
