# Tertaut v3.0 — Dokumen Pengembangan & Checklist Blueprint

Dokumen ini menjadi acuan teknis tunggal agar pengembangan **Tertaut** tetap selaras dengan [Blueprint SaaS Software Licensing (Tertaut)](./blueprint.md) dan [Arsitektur & Referensi API](./architecture.md).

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
- [x] Skema & migrasi SQLx (`crates/tertaut-server/migrations/0001..0010`), termasuk `Mode Test` per produk (`tt_test_` vs `tt_live_`), isolasi saldo payout (`is_test = FALSE`), dan ledger komisi reseller (`reseller_commission_entries`).
- [x] Keamanan outbound HTTP anti-Redirect-SSRF (`Policy::none()` + `validate_safe_external_url`).
- [x] Ed25519 offline lease signing/verification (JSON & MessagePack), grace period, clock rollback detection, & HWID drift tolerance.
- [x] Air-gapped challenge-response (`TAUT-REQ` / `TAUT-RES`) dengan opsi format `json` / `msgpack` & local-first usage metering batch sync (terhubung ke pengurangan `credit_wallets`).
- [x] `better-auth.rs` terintegrasi di Axum (`/api/auth/*`) + Vue client (`better-auth/vue`), Google OAuth (`OAuthPlugin`), Reset Password (`PasswordManagementPlugin`), & Verifikasi Email via Resend API.
- [x] Control Plane CRUD: `/v1/products`, `/v1/licenses`, `/v1/licenses/{id}/revoke`, `/v1/licenses/activate`, `/v1/licenses/floating/heartbeat`, `/v1/licenses/floating/release`.
- [x] Dual-Track Billing Webhook handler (`/v1/webhooks/{provider}/{app_id}`) dengan verifikasi signature wajib untuk Mayar.id, Xendit, Midtrans, Stripe, Polar.sh, Paddle, dan Creem.io + idempotency + auto-issue sesuai `product_prices`.
- [x] Customer Portal (`/portal` + Magic-Link Resend + reset HWID), Free Dev Utilities (`/tools`), & Immutable Audit Logs.
- [x] PostgreSQL Integration Test Suite (`crates/tertaut-server/tests/api_integration.rs`) & CI Postgres service.
- [x] Outbound Webhooks dengan durable `PENDING` outbox di `outbound_webhook_deliveries`, retry inline 3x + HMAC-SHA256, & worker periodik 60 detik (`run_retry_worker`) untuk `PENDING` & `FAILED`.
- [x] Releases Ed25519 signing & Tauri `GET /v1/releases/{app_id}/latest.json` (metadata + signature + `pub_date`; artifact hosting eksternal).
- [x] Platform SaaS Subscription Webhook (`POST /v1/webhooks/platform/{provider}`) untuk aktivasi/pembatalan `vendor_subscriptions` via webhook terverifikasi.
- [x] Package Proxy Streaming (`GET`/`HEAD` + `Range` header forwarding via `bytes_stream()`, tanpa buffer 50 MB di RAM; 1 upstream per ekosistem).
- [x] Immutable Audit Chain verification penuh dengan batch pagination (tanpa batas 5000 baris).
- [x] SAML SSO ACS Callback (`POST /api/auth/sso/saml2/callback`) dengan verifikasi XML-DSig X.509 (`roxmltree` + C14N + OpenSSL), `Set-Cookie` sesi `better-auth` + redirect `303`, & SCIM user/session sync.
- [x] Xendit SaaS Subscription Checkout (`POST /v1/account/plan/checkout`), Payout Disbursement guard atomik (`POST /v1/account/payouts/{id}/disburse`), & rekonsiliasi otomatis via webhook Xendit + poller `run_payout_reconciler`.
- [x] Reseller Self-Serve Key, perhitungan komisi otomatis (`reseller_commission_entries`), & payout saldo komisi (`GET /v1/reseller/commissions`, `POST /v1/reseller/orgs/{id}/payout`).
- [x] 1-Click Migrator pagination penuh (hingga 500 halaman / 50.000 lisensi) & CI `cargo fmt --check` + `cargo clippy`.
- [x] Xendit SaaS Checkout UI (`GlobalOrdersPayoutPanel.vue` → `POST /v1/account/plan/checkout`) & Reseller Self-Serve Key + `commission_bps` (`POST /v1/reseller/orgs/{id}/issue` via `x-tertaut-reseller-key`).
- [x] `@tertaut/sdk` selaras ke endpoint `/v1/*` (`hwidHash`, `signedLease`, `airgapExchange`, `syncMetering`).
- [x] Custom Domains: verifikasi DNS TXT via Cloudflare DoH, resolusi `Host` header, provisioning TLS otomatis via `CADDY_ADMIN_URL` atau `CLOUDFLARE_ZONE_ID`+`CLOUDFLARE_API_TOKEN`, serta fallback config Caddy/Nginx (`GET /v1/domains/{id}/proxy-config`).
- [x] Multi-Language FFI Wrappers (`.NET`, `Go`, `Swift`, `C++`): seluruh wrapper membungkus `tertaut-ffi` (HWID + Ed25519 offline) serta menyediakan helper HTTP (`activate`/`Activate`, `syncMetering`/`SyncMetering`).

> **Catatan verifikasi (8 Des 2026):** Seluruh backlog P0–P3 di §3 telah diselesaikan dan diverifikasi.

---

## 3. Backlog Perbaikan (Hasil Verifikasi 8 Desember 2026) — Selesai

### 3.1 Kritis (blocker rilis)

- [x] **P0 — Wallet top-up/debit:** Diganti ke tabel `credit_wallet_transactions` (migrasi `0011`) dengan unique index pada `(app_id, payment_reference)` dan `(app_id, tx_type, idempotency_key)` dalam transaksi atomik.

### 3.2 Tinggi

- [x] **P1 — Sandbox payout:** `sandbox_mode` dicek sebelum `PLATFORM_XENDIT_SECRET_KEY` dan langsung menyelesaikan status ke `PAID` tanpa memanggil `api.xendit.co`.
- [x] **P1 — Saldo payout `PROCESSING`:** `ledger_payouts.rs` menghitung `status IN ('PENDING', 'PROCESSING', 'PAID')` sebagai withdrawn.
- [x] **P1 — CI `cargo fmt --check`:** Seluruh workspace diformat bersih dengan `cargo fmt --all`.
- [x] **P1 — Job publish PyPI:** Pengecekan `PYPI_API_TOKEN` dipindahkan ke level step melalui `env` pada `.github/workflows/publish-sdk.yml`.

### 3.3 Sedang

- [x] **P2 — HWID portabel:** `tertaut-sdk` (`portable_hwid_current_device`), `tertaut-ffi` (`tertaut_fingerprint_current_device`), Python, dan JVM memakai format kanonik SHA-256 `compute_portable_hwid` dengan fallback `machine_id` kosong yang seragam + test vektor tetap.
- [x] **P2 — Drift env/Helm:** `PLATFORM_XENDIT_WEBHOOK_TOKEN`, `CADDY_ADMIN_URL`, `CLOUDFLARE_ZONE_ID`, `CLOUDFLARE_API_TOKEN`, `TERTAUT_API_KEY`, dan `CORS_ALLOWED_ORIGINS` disinkronkan di `config/env.manifest.json`, `.env.example`, `values.yaml`, `secret.yaml`, dan `deployment.yaml`.
- [x] **P2 — Komisi reseller:** `gross_amount_cents` & `currency` dihitung server-side dari `product_prices`/`projects`; saldo & payout dipisah per `currency` (`balancesByCurrency`); payout membuat `payout_requests`; UI ditambahkan di `ResellersSection.vue`.
- [x] **P2 — Hardening SAML:** Validasi `Destination`, `AudienceRestriction`, `InResponseTo`, serta cache anti-replay `saml_assertion_replays` (migrasi `0011`) + unit test.

### 3.4 Rendah

- [x] **P3 — Dokumentasi:** `premature-features-audit.md` dihapus permanen dan digantikan oleh backlog §3 yang sudah selesai di dokumen ini.

---

## 4. Aturan Kerja & Commit

- Setiap perubahan backend/frontend wajib lulus `cargo test --workspace`, `cd packages/sdk && bun test && bun run typecheck`, dan `bun run build:web` sebelum commit.
- Selalu konfirmasi ke pemilik proyek sebelum menjalankan `git commit` di akhir sesi.
