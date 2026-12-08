# Tertaut C++17 / JUCE SDK

Header C++17 (`include/tertaut.hpp`) membungkus `tertaut-ffi` (`libtertaut_ffi`) untuk:

- Fingerprinting perangkat keras deterministik (`fingerprintCurrentDevice`)
- Verifikasi offline Ed25519 Signed Lease (`verifyLeaseOfflineJson`) tanpa dependensi HTTP/TLS eksternal (ideal untuk plugin audio VST3/AU/CLAP & aplikasi desktop).
- Aktivasi online (`activate`) dan sinkronisasi metering (`syncMetering`) otomatis tersedia saat `libcurl` ditemukan oleh CMake atau `<curl/curl.h>` tersedia di include path.
