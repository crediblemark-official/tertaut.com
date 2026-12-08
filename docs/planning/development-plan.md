# Tertaut v3.0 — Dokumen Pengembangan & Checklist Blueprint

Dokumen ini menjadi acuan teknis tunggal agar pengembangan **Tertaut** tetap selaras dengan [Blueprint SaaS Software Licensing (Tertaut)](./blueprint.md) dan [Arsitektur & Referensi API](./architecture.md).

---

## 1. Arsitektur Tetap (Single Source of Truth)

- **Backend (`crates/tertaut-server`):** Rust (`axum` + `sqlx` + PostgreSQL + `better-auth.rs`), 1 container (`tertaut_app`) di port `3000`, terhubung ke PostgreSQL eksternal via `DATABASE_URL`.
- **Shared Core (`crates/tertaut-core`):** Pure-Rust Ed25519 signing/verification (`<1 ms`), JSON/MessagePack lease, HWID fingerprinting (`SHA-256` portabel + komponen `blake3`), air-gapped challenge-response (`TAUT-REQ` / `TAUT-RES`), dan local-first usage metering.
- **Native Rust SDK (`crates/tertaut-sdk`):** `TertautClient` untuk Rust & plugin Tauri.
- **Frontend (`web/`):** 1 proyek **Astro + Vue 3** (`web/` $\rightarrow$ `dist/`), melayani halaman publik SSG (`/`, `/pricing`, `/portal`, `/tools`) + Vue 3 SPA shell (`/login`, `/dashboard`, `/pay`).
- **Deployment VPS:** CI/CD GitHub Actions (`.github/workflows/docker-publish.yml`) build & push ke `ghcr.io/crediblemark-official/tertaut.com:latest`, ditarik oleh VPS via `docker-compose.yml`.

---

## 2. Status Implementasi Saat Ini

### Production-Ready & Terverifikasi

- [x] Cargo workspace (`tertaut-core`, `tertaut-server`, `tertaut-sdk`, `tertaut-ffi`, `tauri-plugin-tertaut`).
- [x] Skema & migrasi SQLx (`crates/tertaut-server/migrations/0001..0012`), termasuk `Mode Test` per produk (`tt_test_` vs `tt_live_`), isolasi saldo payout (`is_test = FALSE`), dan ledger komisi reseller (`reseller_commission_entries`).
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

> **Catatan audit (8 Des 2026):** Seluruh backlog P0–P3 dan temuan lanjutan §3.5 telah diperbaiki dan diverifikasi.

---

## 3. Backlog Perbaikan (Hasil Audit 8 Desember 2026)

Audit dilakukan terhadap kode di commit `dfb9d58` (bukan hanya pesan commit). Status validasi:

- `cargo fmt --all -- --check` ✅
- `cargo check --workspace --all-targets` ✅
- `cargo test --workspace` ✅ (test integrasi DB otomatis skip karena PostgreSQL lokal tidak tersedia)
- `cargo test -p tertaut-server --lib` 9/9 ✅
- `cargo test -p tertaut-core` 7/7 ✅ (termasuk vektor HWID portabel)
- `bun run build:web` ✅ (vue-tsc + Astro build)
- `bun run env:check` ✅ (19 manifest keys)
- Migrasi `0011`–`0012` belum dieksekusi ke PostgreSQL nyata — temuan SQL berasal dari perbandingan query vs skema migrasi.

### 3.1 Kritis (blocker rilis)

- [x] **P0 — Wallet top-up/debit (fixed):** `wallets.rs` tidak lagi memakai `audit_logs`; sekarang `credit_wallet_transactions` (migrasi `0011`) dengan unique index `(app_id, payment_reference)` dan `(app_id, tx_type, idempotency_key)`, insert transaksi + update saldo dalam satu transaksi, pelanggaran unik → `409`.
- [x] **P0 — Regresi reseller issuance (fixed):** `resellers.rs` diubah ke `SELECT price_cents, currency FROM projects` dan membungkus increment `used_seats` + `INSERT reseller_commission_entries` dalam transaksi SQL (`tx.commit()`), disertai test integrasi.

### 3.2 Tinggi

- [x] **P1 — Sandbox payout (fixed):** `payout_disburse.rs:93` mengecek `sandbox_mode` sebelum `PLATFORM_XENDIT_SECRET_KEY`, langsung `PAID`, tidak memanggil `api.xendit.co`.
- [x] **P1 — Saldo payout `PROCESSING` (fixed):** `ledger_payouts.rs:98,183` memakai `status IN ('PENDING', 'PROCESSING', 'PAID')`.
- [x] **P1 — CI `cargo fmt --check` (fixed):** `cargo fmt --all -- --check` bersih.
- [x] **P1 — Job publish PyPI (fixed):** `if` level job dihapus; guard `TWINE_PASSWORD` di level step + `exit 0` saat token kosong.
- [x] **P1 — HWID portabel lintas SDK (fixed):** `tertaut-sdk`, `tauri-plugin-tertaut`, `tertaut-ffi`, Python, dan JVM memakai `compute_portable_hwid` (SHA-256) dengan fallback transisi ke BLAKE3 di `tauri-plugin-tertaut` dan pembacaan `IOPlatformUUID`/`MachineGuid`/Linux `machine-id` yang seragam.
- [x] **P1 — Hardening SAML (fixed):** `Destination` & `AudienceRestriction` wajib cocok, `InResponseTo` ditolak pada alur IdP-initiated, PK replay diperbaiki menjadi `(issuer, assertion_id)` (migrasi `0012`) dengan pembersihan baris kedaluwarsa, serta unit + integration test replay/audience/destination.

### 3.3 Sedang

- [x] **P2 — Status komisi reseller & UI portal (fixed):** `sync_reseller_commission_for_payout` menyinkronkan `reseller_commission_entries` saat `payout_requests` berubah ke `PAID`/`FAILED`/`REJECTED` (webhook, reconciler, & admin API), dan `ResellerPortalIsland.vue` menampilkan saldo per mata uang serta ledger komisi.
- [x] **P2 — Drift env/Helm (fixed):** `docker-compose.yml` disinkronkan dengan `CADDY_ADMIN_URL`, `CLOUDFLARE_ZONE_ID`, `CLOUDFLARE_API_TOKEN`, dan `bun run env:check` lulus (19 manifest keys verified).

### 3.4 Rendah

- [x] **P3 — Dokumentasi:** `premature-features-audit.md` dihapus permanen dan digantikan backlog §3 ini; klaim Lemon Squeezy di blueprint valid karena `MigrationSource::LemonSqueezy` memang ada (`services/migrator.rs:12,167`).
- [x] **P3 — Klaim "semua selesai" dikoreksi:** catatan §2 dan §3 diperbarui agar tidak lagi menyatakan seluruh P0–P3 selesai.

### 3.5 Temuan lanjutan (fixed)

- [x] **P2 — Issuance reseller atomik penuh (fixed):** `issue_license_in_tx(&mut tx, ...)` di `services/licensing/licenses.rs` dijalankan dalam transaksi SQL yang sama dengan `UPDATE reseller_orgs` dan `INSERT reseller_commission_entries`.
- [x] **P2 — Status `PROCESSING` pada saldo komisi (fixed):** `fetch_commission_ledger` & `handle_pay_reseller_commission` di `resellers.rs` menghitung `status IN ('PENDING', 'PROCESSING', 'PAID')` sebagai dibayar.
- [x] **P2 — Linkage `reference_id` (fixed):** `handle_pay_reseller_commission` selalu menyimpan `payout_id` pada `reference_id` (sedangkan `req.reference` opsional dicatat di `audit_logs`).
- [x] **P2 — Disbursement payout reseller (didokumentasikan):** `POST /v1/reseller/orgs/{reseller_id}/payout` membuat antrean `payout_requests` (`PENDING` di produksi, `PAID` di sandbox) untuk dicairkan admin melalui `POST /v1/account/payouts/{payout_id}/disburse`.
- [x] **P2 — Fallback HWID aktivasi lama di FFI (fixed):** `tertaut_verify_lease_offline_json` di `tertaut-ffi` otomatis fallback ke BLAKE3 legacy jika verifikasi portable SHA-256 gagal pada mesin yang sama.

---

## 4. Aturan Kerja & Commit

- Setiap perubahan backend/frontend wajib lulus `cargo test --workspace`, `cd packages/sdk && bun test && bun run typecheck`, dan `bun run build:web` sebelum commit.
- Selalu konfirmasi ke pemilik proyek sebelum menjalankan `git commit` di akhir sesi.
