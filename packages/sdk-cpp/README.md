# Tertaut C++17 / JUCE SDK (`BETA`)

Header C++17 (`include/tertaut.hpp`) membungkus `tertaut-ffi` (`libtertaut_ffi`) untuk:

- Fingerprinting perangkat keras deterministik (`fingerprint_current_device`)
- Verifikasi offline Ed25519 Signed Lease (`verify_lease_offline_json`) tanpa dependensi HTTP/TLS eksternal (ideal untuk plugin audio VST3/AU/CLAP & aplikasi desktop).

> **Status `BETA`**: Untuk aktivasi online (`POST /v1/licenses/activate`) atau sinkronisasi metering (`POST /v1/metering/sync`), gunakan HTTP client native aplikasi host atau SDK `.NET` / `Go` / `Swift` / `Rust` / `@tertaut/sdk`.
