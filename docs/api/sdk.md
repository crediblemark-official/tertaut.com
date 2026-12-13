# Ekosistem SDK Tertaut (v3.0)

Tertaut menyediakan SDK untuk verifikasi **Ed25519 offline (`<1 ms`)**, fingerprinting perangkat (**HWID**), aktivasi, dan local-first usage metering di berbagai platform.

> Untuk panggilan HTTP langsung dari backend Anda, lihat **[Server-to-Server API](/docs/api/server-to-server/)**.
>
> **Catatan HWID & FFI**: Seluruh SDK (Rust, Tauri, FFI, Python, JVM) memakai format HWID portabel **SHA-256** (`hwid_<32 hex>`) atas `{product_id}|{os_family}|{machine_id}` dengan fallback otomatis ke BLAKE3 legacy di `tertaut-ffi` dan `tauri-plugin-tertaut`. Keempat wrapper FFI (`C++`, `Go`, `C#/.NET`, `Swift`) juga menyediakan helper HTTP (`activate` / `syncMetering`).

---

## Ringkasan Paket SDK

| Bahasa / Platform                 | Lokasi di Repo                            | Mekanisme Kriptografi                                     |
| :-------------------------------- | :---------------------------------------- | :-------------------------------------------------------- |
| **Rust (Native)**                 | `crates/tertaut-sdk`                      | `tertaut-core` (`ed25519-dalek` + `SHA-256` / `blake3`)   |
| **Tauri v2 Plugin**               | `crates/tauri-plugin-tertaut`             | Membungkus `tertaut-sdk` + `app_data_dir` lease cache     |
| **TypeScript / Node / Browser**   | `packages/sdk` (`@tertaut/sdk`)           | WebCrypto `crypto.subtle` (`verifyEd25519LeaseOffline`)   |
| **Python 3.10+**                  | `packages/sdk-python`                     | `cryptography` Ed25519 + `SHA-256` HWID portabel          |
| **JVM / Kotlin (desktop/server)** | `packages/sdk-jvm`                        | JDK 17+ `java.security` Ed25519 (zero dependency)         |
| **C ABI & C++17 / JUCE**          | `crates/tertaut-ffi` + `packages/sdk-cpp` | `libtertaut_ffi` (`cdylib` / `staticlib`) + `tertaut.hpp` |
| **Go (cgo)**                      | `packages/sdk-go`                         | Link statis ke `libtertaut_ffi.a`                         |
| **C# / .NET 8**                   | `packages/sdk-dotnet`                     | P/Invoke ke `tertaut_ffi`                                 |
| **Swift (macOS / iOS)**           | `packages/sdk-swift`                      | `CTertautFFI` modulemap ke `tertaut_ffi`                  |

---

## 1. TypeScript / JavaScript (`@tertaut/sdk`)

Verifikasi Signed Lease Ed25519 secara offline tanpa dependensi eksternal menggunakan WebCrypto:

```ts
import { verifyEd25519LeaseOffline } from "@tertaut/sdk";

const result = await verifyEd25519LeaseOffline(signedLease, {
  publicKeyB64: "BASE64_ED25519_PUBLIC_KEY",
  currentHwid: "hwid_device_hash",
});

if (!result.valid) {
  throw new Error(`Lisensi ditolak: ${result.reason}`);
}
```

Atau gunakan **Managed Payment** (`mp_test_...` / `mp_live_...`) untuk membuat Payment Link dan memverifikasi webhook HMAC (`x-tertaut-signature`):

```ts
import { Tertaut } from "@tertaut/sdk";

const tertaut = new Tertaut({
  apiKey: "mp_test_xxx",
  baseUrl: "https://tertaut.com",
});

const link = await tertaut.payments.create({
  orderId: "ORD-2026-001",
  amount: 50_000,
  currency: "IDR",
  paymentMethod: "qris",
});

const isValid = await Tertaut.verifyWebhookSignature(rawBody, sigHeader, webhookSecret);
```

---

## 2. Rust (`tertaut-sdk`) & Tauri v2 (`tauri-plugin-tertaut`)

```rust
use tertaut_sdk::{TertautClient, TertautConfig};

let client = TertautClient::new(TertautConfig {
    server_url: "https://api.tertaut.com".into(),
    product_id: "app_studio_pro".into(),
    public_key_b64: "BASE64_ED25519_PUBLIC_KEY".into(),
});

let hwid = client.fingerprint_current_device();
let activated = client.activate("TT-XXXX-XXXX-XXXX", Some(&hwid.primary_hash), Some("My-PC")).await?;
let verified = client.verify_offline(&activated.signed_lease, Some(hwid.primary_hash), None)?;
```

Untuk aplikasi Tauri v2, daftarkan `tauri_plugin_tertaut::init(config)` di `src-tauri/src/main.rs` dan panggil `activateLicense()` / `verifyCachedLicense()` dari frontend melalui `crates/tauri-plugin-tertaut/guest-js/index.ts`. Lihat contoh lengkap di `examples/tauri-vue-tertaut/`.

---

## 3. Python (`packages/sdk-python`)

```python
from tertaut import TertautClient, TertautConfig

client = TertautClient(TertautConfig(
    server_url="https://api.tertaut.com",
    product_id="app_studio_pro",
    public_key_b64="BASE64_ED25519_PUBLIC_KEY",
))

res = client.activate("TT-XXXX-XXXX-XXXX")
verified = client.verify_offline(res["signedLease"], current_hwid=client.fingerprint_current_device())
```

---

## 4. JVM / Kotlin desktop dan server (`packages/sdk-jvm`)

Paket ini menargetkan Java 17+ JVM. Paket ini belum mendukung Android karena memakai API `java.net.http` yang tidak tersedia pada Android. Paket Go, .NET, Swift, JVM, dan C++ saat ini tersedia sebagai source di repositori dan belum dipublikasikan ke registry. Cakupan helper HTTP tiap wrapper juga berbeda; lihat API publik di source wrapper sebelum memilihnya.

```java
import com.tertaut.sdk.TertautOfflineVerifier;

var res = TertautOfflineVerifier.verifyOffline(lease, publicKeyB64, currentHwid, null, null);
if (!res.valid()) {
    throw new SecurityException("Invalid license: " + res.reason());
}
```

---

## 5. C++17 / JUCE, Go, C#/.NET, & Swift (via `tertaut-ffi`)

Build pustaka C ABI terlebih dahulu:

```bash
cargo build --release -p tertaut-ffi
```

Lalu gunakan header `crates/tertaut-ffi/include/tertaut.h` (atau wrapper `packages/sdk-cpp`, `packages/sdk-go`, `packages/sdk-dotnet`, `packages/sdk-swift`).
