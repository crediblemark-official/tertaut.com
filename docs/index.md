# Tertaut v3.0 — Unified Licensing, Entitlement & MoR Connector

**"10 menit pasang, auto-konfigurasi via API/AI Prompt, validasi offline Ed25519 `<1 ms`, terhubung ke pembayaran lokal & global."**

---

## Pilih Jalur Integrasi Anda

| Jalur                      | Cocok Untuk                          | Fitur Utama                                                                                     | Mulai Dari                                            |
| :------------------------- | :----------------------------------- | :---------------------------------------------------------------------------------------------- | :---------------------------------------------------- |
| **SaaS & Web App**         | Web app, API service, AI wrapper     | Auto-sync paket (`/sync`), cek hak akses (`/entitlements`), harga dinamis `overrideAmountCents` | [SaaS & Entitlements](/docs/guide/saas-entitlements/) |
| **Desktop / CLI / Plugin** | Tauri, Electron, Rust, C++/JUCE, CLI | 6 model lisensi, HWID binding, validasi offline Ed25519 `<1 ms`, Air-Gap, Releases Updater      | [Licensing & Ed25519](/docs/guide/licensing-ed25519/) |
| **AI Agent / Terminal**    | Integrasi cepat via AI coding agent  | Salin **AI Prompt** dinamis dari Dashboard + verifikasi otomatis via `GET /verify`              | [Quickstart & .env](/docs/guide/getting-started/)     |

---

## Arsitektur 3 Lapis

| Lapisan       | Komponen                    | Protokol / Standar         | Fungsi Utama                                                                                  |
| :------------ | :-------------------------- | :------------------------- | :-------------------------------------------------------------------------------------------- |
| **Komersial** | Checkout & MoR Connector    | HTTPS REST, Webhook HMAC   | Hosted Checkout `/pay/`, multi-plan pricing, kupon, harga dinamis, settlement ledger & payout |
| **Inti**      | Core & Cryptographic Signer | Ed25519, BLAKE3            | Engine entitlement SaaS, HWID/seat guard, updater maintenance check, dan signing lease        |
| **Klien**     | Native SDK & Package Proxy  | In-memory verify, HTTP API | Verifikasi tanda tangan lokal `<1 ms`, metering lokal, air-gap, dan proxy repo privat         |

---

## Tautan Penting

- [Quickstart & `.env`](/docs/guide/getting-started/) — Siapkan 4 kredensial dan jalankan integrasi pertama.
- [API Reference (RapiDoc)](/docs/api-reference/) — Eksplorasi endpoint REST interaktif + _Try It Out_ (`/openapi.json`).
- [SDK Multi-Bahasa](/docs/api/sdk/) — `@tertaut/sdk`, Rust, Tauri, Python, JVM/Android, Go, C#, Swift, C++17.
- [Checkout, Kupon & Test/Live](/docs/guide/checkout-and-billing/) — Uji alur pembayaran di mode `TEST` dan `LIVE`.
