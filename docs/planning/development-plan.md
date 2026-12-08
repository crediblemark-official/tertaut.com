# Tertaut v3.0 — Dokumen Pengembangan & Checklist Blueprint

Dokumen ini menjadi acuan teknis tunggal agar pengembangan **Tertaut** tetap selaras dengan [Blueprint SaaS Software Licensing (Tertaut)](./blueprint.md), [Arsitektur & Referensi API](./architecture.md), dan hasil audit di [premature-features-audit.md](./premature-features-audit.md).

---

## 1. Arsitektur Tetap (Single Source of Truth)

- **Backend (`crates/tertaut-server`):** Rust (`axum` + `sqlx` + PostgreSQL + `better-auth.rs`), 1 container (`tertaut_app`) di port `3000`, terhubung ke PostgreSQL eksternal via `DATABASE_URL`.
- **Shared Core (`crates/tertaut-core`):** Pure-Rust Ed25519 signing/verification (`<1 ms`), JSON/MessagePack lease, HWID fingerprinting (`blake3`), air-gapped challenge-response (`TAUT-REQ` / `TAUT-RES`), dan local-first usage metering.
- **Native Rust SDK (`crates/tertaut-sdk`):** `TertautClient` untuk Rust & plugin Tauri.
- **Frontend (`web/`):** 1 proyek **Astro + Vue 3** (`web/` $\rightarrow$ `dist/`), melayani halaman publik SSG (`/`, `/pricing`, `/portal`, `/tools`) + Vue 3 SPA shell (`/login`, `/dashboard`, `/pay`).
- **Deployment VPS:** CI/CD GitHub Actions (`.github/workflows/docker-publish.yml`) build & push ke `ghcr.io/crediblemark-official/tertaut.com:latest`, ditarik oleh VPS via `docker-compose.yml`.

---

## 2. Status Implementasi Saat Ini

### Production-Ready & Terverifikasi

- [x] Cargo workspace (`tertaut-core`, `tertaut-server`, `tertaut-sdk`, `tertaut-ffi`, `tauri-plugin-tertaut`).
- [x] Skema & migrasi SQLx (`crates/tertaut-server/migrations/0001..0009`), termasuk `Mode Test` per produk (`tt_test_` vs `tt_live_`) dan isolasi saldo payout (`is_test = FALSE`).
- [x] Keamanan outbound HTTP anti-Redirect-SSRF (`Policy::none()` + `validate_safe_external_url`).
- [x] Ed25519 offline lease signing/verification (JSON & MessagePack), grace period, clock rollback detection, & HWID drift tolerance.
- [x] Air-gapped challenge-response (`TAUT-REQ` / `TAUT-RES`) dengan opsi format `json` / `msgpack` & local-first usage metering batch sync (terhubung ke pengurangan `credit_wallets`).
- [x] `better-auth.rs` terintegrasi di Axum (`/api/auth/*`) + Vue client (`better-auth/vue`), Google OAuth (`OAuthPlugin`), Reset Password (`PasswordManagementPlugin`), & Verifikasi Email via Resend API.
- [x] Control Plane CRUD: `/v1/products`, `/v1/licenses`, `/v1/licenses/{id}/revoke`, `/v1/licenses/activate`, `/v1/licenses/floating/heartbeat`, `/v1/licenses/floating/release`.
- [x] Dual-Track Billing Webhook handler (`/v1/webhooks/{provider}/{app_id}`) dengan verifikasi signature wajib untuk Mayar.id, Xendit, Midtrans, Stripe, Polar.sh, Paddle, dan Creem.io + idempotency + auto-issue sesuai `product_prices`.
- [x] Customer Portal (`/portal` + Magic-Link Resend + reset HWID), Free Dev Utilities (`/tools`), & Immutable Audit Logs.
- [x] PostgreSQL Integration Test Suite (`crates/tertaut-server/tests/api_integration.rs`) & CI Postgres service.
- [x] Outbound Webhooks dengan durable `PENDING` outbox di `outbound_webhook_deliveries`, retry inline 3x + HMAC-SHA256, & startup recovery (`retry_pending_deliveries`).
- [x] Releases Ed25519 signing & Tauri `GET /v1/releases/{app_id}/latest.json` (metadata + signature + `pub_date`; artifact hosting eksternal).
- [x] Platform SaaS Subscription Webhook (`POST /v1/webhooks/platform/{provider}`) untuk aktivasi/pembatalan `vendor_subscriptions` via webhook terverifikasi.
- [x] Package Proxy Streaming (`GET`/`HEAD` + `Range` header forwarding via `bytes_stream()`, tanpa buffer 50 MB di RAM; 1 upstream per ekosistem).
- [x] Immutable Audit Chain verification penuh dengan batch pagination (tanpa batas 5000 baris).
- [x] SAML SSO ACS Callback (`POST /api/auth/sso/saml2/callback`) & SCIM → `better-auth.rs` user/session sync.
- [x] Xendit SaaS Subscription Checkout (`POST /v1/account/plan/checkout`) & Payout Status API (`POST /v1/account/payouts/{payout_id}/status`).
- [x] 1-Click Migrator pagination penuh (hingga 500 halaman / 50.000 lisensi) & CI `cargo fmt --check` + `cargo clippy`.
- [x] Xendit SaaS Checkout UI (`GlobalOrdersPayoutPanel.vue` → `POST /v1/account/plan/checkout`) & Reseller Self-Serve Key + `commission_bps` (`POST /v1/reseller/orgs/{id}/issue` via `x-tertaut-reseller-key`).
- [x] `@tertaut/sdk` selaras ke endpoint `/v1/*` (`hwidHash`, `signedLease`, `airgapExchange`, `syncMetering`).

### BETA (Fungsional Terbatas / API-Only)

- [ ] **Custom Domains (`BETA`):** Verifikasi DNS TXT via Cloudflare DoH + resolusi `Host` header + generator config reverse proxy Caddy/Nginx (`GET /v1/domains/{id}/proxy-config`); TLS/edge routing dikelola oleh reverse proxy pengguna.
- [ ] **Reseller Orgs (`BETA`):** API kuota, penerbitan self-serve (`x-tertaut-reseller-key`), pelacakan `commission_bps`, & UI Portal Mitra (`/reseller/` + `GET /v1/reseller/me`) sudah aktif.
- [ ] **Payout Requests (`BETA`):** Pencatatan antrean `PENDING`, API status `PROCESSING`/`PAID`/`REJECTED`, & `POST /v1/account/payouts/{id}/disburse` (Xendit Disbursement / sandbox).
- [ ] **Multi-Language FFI Wrappers (`BETA` — `.NET`, `Go`, `Swift`, `C++`):** `.NET`, `Go`, dan `Swift` memiliki helper HTTP stdlib (`Activate`, `SyncMetering`) selain `tertaut-ffi`; `C++` tetap offline-only (HWID + Ed25519).
- [ ] **SAML SSO (`BETA`):** `POST /api/auth/sso/saml2/callback` memverifikasi `Issuer` + `NameID` + `NotBefore`/`NotOnOrAfter` + status SCIM; verifikasi tanda tangan XML-DSig X.509 penuh belum dipasang.

---

## 3. Aturan Kerja & Commit

- Setiap perubahan backend/frontend wajib lulus `cargo test --workspace`, `cd packages/sdk && bun test && bun run typecheck`, dan `bun run build:web` sebelum commit.
- Selalu konfirmasi ke pemilik proyek sebelum menjalankan `git commit` di akhir sesi.
