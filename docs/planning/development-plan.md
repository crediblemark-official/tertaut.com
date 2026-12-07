# Tertaut v3.0 — Dokumen Pengembangan & Checklist Blueprint

Dokumen ini menjadi acuan teknis tunggal agar pengembangan **Tertaut** tetap selaras dengan [Blueprint SaaS Software Licensing (Tertaut)](./blueprint.md) dan [Arsitektur & Referensi API](./architecture.md).

---

## 1. Arsitektur Tetap (Single Source of Truth)

- **Backend (`crates/tertaut-server`):** Rust (`axum` + `sqlx` + PostgreSQL + `better-auth.rs`), 1 container (`tertaut_app`) di port `3000`, terhubung ke PostgreSQL eksternal via `DATABASE_URL`.
- **Shared Core (`crates/tertaut-core`):** Pure-Rust Ed25519 signing/verification (`<1 ms`), JSON/MessagePack lease, HWID fingerprinting (`blake3`), air-gapped challenge-response (`TAUT-REQ` / `TAUT-RES`), dan local-first usage metering.
- **Native Rust SDK (`crates/tertaut-sdk`):** `TertautClient` untuk `crates.io` & plugin Tauri.
- **Frontend (`web/`):** 1 proyek **Astro + Vue 3** (`web/` $\rightarrow$ `dist/`), melayani halaman publik SSG (`/`, `/pricing`, `/portal`, `/tools`) + Vue 3 SPA shell (`/login`, `/dashboard`).
- **Deployment VPS:** CI/CD GitHub Actions (`.github/workflows/docker-publish.yml`) build & push ke `ghcr.io/crediblemark-official/tertaut.com:latest`, ditarik oleh VPS via `docker-compose.yml`.

---

## 2. Status Implementasi Saat Ini

### Sudah Selesai & Terverifikasi

- [x] Cargo workspace (`tertaut-core`, `tertaut-server`, `tertaut-sdk`) + backup kode lama di branch `backup/v2.3-bun-elysia`.
- [x] Skema & migrasi SQLx (`crates/tertaut-server/migrations/0001_tertaut_v3_upgrade.sql`).
- [x] Ed25519 offline lease signing/verification (JSON & MessagePack), grace period, clock rollback detection, & HWID drift tolerance.
- [x] Air-gapped challenge-response (`TAUT-REQ` / `TAUT-RES`) & local-first usage metering batch sync.
- [x] `better-auth.rs` terintegrasi di Axum (`/api/auth/*`) + Vue client (`better-auth/vue`).
- [x] Control Plane CRUD: `/v1/products`, `/v1/licenses`, `/v1/licenses/{id}/revoke`, `/v1/licenses/activate`, `/v1/licenses/floating/heartbeat`.
- [x] Dual-Track Billing Webhook handler (`/v1/webhooks/{provider}/{app_id}`) untuk Mayar.id, Xendit, Midtrans, Stripe, Polar.sh, Paddle, Creem.io (HMAC verification + idempotency + auto-issue/auto-revoke).
- [x] 1-Click Migrator (`/v1/migrator/import`) untuk Lemon Squeezy, Polar.sh, Keygen tanpa ganti kunci.
- [x] License-Gated Package Proxy (`/proxy/{ecosystem}/{app_id}/*`) untuk npm, Cargo, Composer, Docker, GitHub.
- [x] White-Label Customer Portal (`/portal` + Magic-Link + reset HWID), Free Dev Utilities (`/tools`), Reseller Orgs API, Custom Domains API, & Immutable Audit Logs.

---

## 3. Backlog Pengembangan Berikutnya (Sesuai Blueprint)

### Prioritas 1 — Production Hardening & Integration Testing

- [x] **Auth Middleware di Endpoint Vendor:** Extractor `CurrentSession<AppAuthSchema>` dari `better-auth.rs` terpasang pada `/v1/products`, `/v1/licenses`, `/v1/licenses/{id}/revoke`, `/v1/migrator/import`, `/v1/reseller/orgs`, `/v1/domains`, `/v1/audit-logs`, `/v1/billing-connectors`, dan `/v1/proxy-upstreams`.
- [x] **Transactional Email (Resend):** Pengiriman token Magic-Link Customer Portal terhubung ke Resend API (`RESEND_API_KEY`, `MAIL_FROM`, `EMAIL_REPLY_TO`).
- [x] **PostgreSQL Integration Test Suite:** Integration test end-to-end di `crates/tertaut-server/tests/api_integration.rs` (health, auth 401 guard, webhook Mayar + deduplikasi, aktivasi + verifikasi Ed25519 offline, floating heartbeat/release, air-gap exchange, magic-link portal + unlink).

### Prioritas 2 — Kelengkapan Dashboard & Portal

- [x] **UI Manajemen Produk & Billing Connectors:** Form di `DashboardView.vue` untuk membuat produk baru, mengatur `billing_connectors` (webhook secret & track lokal/global), konfigurasi `package_proxy_upstreams`, serta menambah reseller & custom domain.
- [x] **Verifikasi DNS Custom Domain:** Endpoint `POST /v1/domains/{domain_id}/verify` (Cloudflare DoH TXT check) + tombol verifikasi di dashboard.
- [x] **Local-First Usage Metering Analytics:** Endpoint `GET /v1/metering/summary` + ringkasan metrik pemakaian di dashboard.

### Prioritas 3 — Ekosistem SDK Multi-Bahasa & GTM

- [x] **Tauri Plugin (`tauri-plugin-tertaut`):** Plugin Tauri v2 (`crates/tauri-plugin-tertaut/` + `guest-js/index.ts`) dengan verifikasi Ed25519 offline, caching lease di `app_data_dir`, HWID binding, dan local-first usage metering. (Publikasi `tertaut-sdk` ke `crates.io` menunggu rilis).
- [x] **Update `@tertaut/sdk` (TypeScript/Node.js):** Menambahkan `verifyEd25519LeaseOffline` berbasis WebCrypto (`crypto.subtle`) tanpa dependensi eksternal di `packages/sdk/src/modules/offlineEd25519.ts`.
- [x] **Python SDK (`packages/sdk-python/`):** `TertautClient` & `verify_ed25519_lease_offline` dengan HWID blake2b, aktivasi, dan metering sync.
- [x] **JVM/Android SDK (`packages/sdk-jvm/`):** `TertautClient` & `TertautOfflineVerifier` zero-dependency (Java 17+ / Kotlin / Android B2B/POS, `java.security` Ed25519 + `HttpClient`).
- [x] **C ABI & C++/JUCE SDK (`crates/tertaut-ffi/` + `packages/sdk-cpp/`):** `tertaut.h` (`cdylib` + `staticlib`) dan header C++17 (`tertaut.hpp`) + CMake untuk VST3/AU serta fondasi FFI bagi C#/.NET, Swift, dan Go.
- [x] **Wrapper FFI Multi-Bahasa (`tertaut-ffi`):** C#/.NET (`packages/sdk-dotnet/`), Swift macOS/iOS (`packages/sdk-swift/`), dan Go (`packages/sdk-go/`).
- [x] **Boilerplate Open-Source:** Template "Tauri v2 + Vue 3 + `tauri-plugin-tertaut` + Stripe/Mayar" di `examples/tauri-vue-tertaut/`.
- [x] **Enterprise Self-Hosted Packaging:** Dockerfile single-binary + Helm Chart di `deploy/helm/tertaut/` (`Chart.yaml`, `values.yaml`, `templates/deployment.yaml`) + endpoint SAML/SCIM.
- [x] **Native OS HWID Probe:** `collect_hardware_signals()` di `tertaut-core` & `fingerprint_current_device()` di `tertaut-sdk` (Linux/macOS/Windows tanpa dependensi C/C++).

---

## 4. Aturan Kerja & Commit

- Setiap perubahan backend/frontend wajib lulus `cargo test --workspace` dan `bun run build:web` sebelum commit.
- Selalu konfirmasi ke pemilik proyek sebelum menjalankan `git commit` di akhir sesi.
