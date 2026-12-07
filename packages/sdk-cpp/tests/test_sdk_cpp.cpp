#include <cassert>
#include <iostream>
#include "tertaut.hpp"

int main() {
    tertaut::Client client("app_vst3_synth", "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=");
    const std::string hwid1 = client.fingerprintCurrentDevice();
    const std::string hwid2 = client.fingerprintCurrentDevice();

    assert(hwid1.rfind("hwid_", 0) == 0);
    assert(hwid1 == hwid2);

    const std::string badRes = client.verifyLeaseOfflineJson("{\"format\":\"json\",\"payload_b64\":\"e30=\",\"signature_b64\":\"AA==\"}", hwid1);
    assert(badRes.find("\"valid\":false") != std::string::npos);

    std::cout << "C++17 SDK TESTS PASSED (hwid=" << hwid1 << ")" << std::endl;
    return 0;
}
