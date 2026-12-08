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

> **Catatan verifikasi (8 Des 2026):** sebagian item di atas sudah ada implementasinya, tetapi masih menyisakan gap yang belum selesai — terutama wallet, payout sandbox, `cargo fmt`/CI, publish PyPI, HWID portabel, sinkronisasi env/Helm, komisi reseller, dan hardening SAML. Rincian beserta acceptance criteria ada di §3.

---

## 3. Backlog Perbaikan (Hasil Verifikasi 8 Desember 2026)

Verifikasi dilakukan dengan membaca diff + kode terkini, bukan menyalin audit lama. Status validasi: `cargo check -p tertaut-server` ✅, `cargo test -p tertaut-server --no-run` ✅, `cargo test -p tertaut-core` 6/6 ✅, test SAML 2/2 ✅, `cargo fmt --all -- --check` ❌. SQL belum dieksekusi karena PostgreSQL lokal tidak tersedia — beberapa bug di bawah hanya muncul saat runtime.

### 3.1 Kritis (blocker rilis)

- [ ] **P0 — Wallet top-up/debit query tabel yang tidak ada.**
      `crates/tertaut-server/src/routes/billing/wallets.rs:123,145,224` memakai `FROM audit_logs`; tabel yang ada hanya `immutable_audit_logs` (`services/audit.rs:67`). Top-up produksi (dengan `paymentReference`) dan top-up/debit dengan `idempotencyKey` akan error 500.
      Perbaikan: ganti sumber query, dan jangan bergantung pada audit log untuk idempotensi (`record_audit_log` dipanggil `let _ =`, jadi dedupe bisa bocor bila audit gagal). Tambahkan unique index pada `(app_id, payment_reference)` / `(app_id, idempotency_key)` di tabel wallet/ledger.
      Acceptance: top-up + debit sukses di produksi dan sandbox; request idempotensi kedua mengembalikan saldo tanpa menambah saldo; ada test integrasi.

### 3.2 Tinggi

- [ ] **P1 — Sandbox payout masih bisa mengirim uang asli.**
      `routes/billing/payout_disburse.rs:92` mengecek `PLATFORM_XENDIT_SECRET_KEY` sebelum `sandbox_mode` (`:198`). Bila key terisi dan `destination_type == "bank"`, sandbox memanggil Xendit nyata.
      Acceptance: cek `sandbox_mode` lebih dulu; test memastikan sandbox tidak pernah memanggil `api.xendit.co`.
- [ ] **P1 — Saldo payout tidak menghitung status `PROCESSING`.**
      `routes/billing/ledger_payouts.rs:98,183` memakai `status IN ('PENDING', 'PAID')`, sehingga payout yang sedang diproses tidak mengurangi saldo → risiko payout ganda.
      Tambahan: payout sandbox berhenti di `PROCESSING` dengan `external_disbursement_id` palsu dan tidak pernah selesai (reconciler hanya jalan bila secret Xendit tersedia).
      Acceptance: `PROCESSING` dihitung sebagai withdrawn; alur sandbox mencapai status final; test menolak payout kedua melebihi saldo.
- [ ] **P1 — CI merah karena `cargo fmt --check`.**
      `.github/workflows/ci.yml:74` menjalankan `cargo fmt --check`, dan `cargo fmt --all -- --check` gagal di banyak file (termasuk yang baru diubah: `payout_disburse.rs`, `resellers.rs`, `saml_sso.rs`, `custom_domains.rs`, `routes/mod.rs`).
      Acceptance: `cargo fmt --all -- --check` bersih; CI hijau.
- [ ] **P1 — Job publish PyPI tidak valid.**
      `.github/workflows/publish-sdk.yml:69` memakai `if: ${{ secrets.PYPI_API_TOKEN != '' }}` di level job. `secrets` tidak tersedia pada `jobs.<job_id>.if` (hanya `github, needs, vars, inputs`).
      Acceptance: pakai `vars.PYPI_API_TOKEN` atau pindahkan pengecekan ke level step via `env`; workflow lolos validasi dan publish jalan saat token ada.

### 3.3 Sedang

- [ ] **P2 — HWID portabel belum tersambung penuh.**
      `compute_portable_hwid` (`crates/tertaut-core/src/hwid.rs:85`, format SHA-256 `hwid_` + 16 byte) belum dipakai `tertaut-sdk/src/lib.rs:77,83` dan `tertaut-ffi/src/lib.rs:33` (masih `compute_hwid_fingerprint` BLAKE3). Python vs JVM hanya cocok di Linux; fallback macOS/Windows berbeda (`platform.node()` vs string kosong).
      Acceptance: SDK Rust/FFI memakai `compute_portable_hwid`; Python/JVM memakai fallback sumber machine-id yang sama; ada test lintas-bahasa dengan vektor tetap.
- [ ] **P2 — Drift env/Helm.**
      `PLATFORM_XENDIT_WEBHOOK_TOKEN`, `CADDY_ADMIN_URL`, `CLOUDFLARE_ZONE_ID`, `CLOUDFLARE_API_TOKEN` belum ada di `config/env.manifest.json` dan `.env.example`; Helm belum memuat `TERTAUT_API_KEY`, `CORS_ALLOWED_ORIGINS`, `PLATFORM_XENDIT_SECRET_KEY`. `env:check` lolos karena manifest-nya sendiri belum diperbarui.
      Acceptance: manifest, `.env.example`, `docker-compose.yml`, dan Helm sinkron; `env:check` menangkap key yang hilang.
- [ ] **P2 — Komisi reseller belum terikat settlement nyata.**
      Akrual `EARNED` hanya di `handle_reseller_issue` (`routes/enterprise/resellers.rs:216`) dan `grossAmountCents` bisa diisi klien → komisi bisa digelembungkan. Ringkasan/payout mencampur IDR & USD. `handle_pay_reseller_commission` hanya mencatat `PAYOUT/PAID` tanpa transfer nyata. Belum ada UI daftar komisi/saldo/ajukan payout.
      Acceptance: akrual berasal dari `billing_ledger_entries`/webhook terverifikasi; saldo dipisah per mata uang; payout terhubung ke disbursement; UI reseller menampilkan ledger.
- [ ] **P2 — Hardening SAML.**
      Sudah menolak assertion unsigned dan mengembalikan cookie sesi, tetapi belum memeriksa `Destination`, `AudienceRestriction`, `InResponseTo`, dan replay (assertion ID). C14N custom berisiko gagal dengan IdP nyata; test hanya mencakup XML sempit.
      Acceptance: validasi audience/destination/InResponseTo + cache anti-replay; uji dengan response IdP nyata (mis. Okta/Entra) di staging.

### 3.4 Rendah

- [ ] **P3 — Dokumentasi.** `docs/planning/blueprint.md` masih menyebut Lemon Squeezy/Gumroad sebagai target kompatibilitas; `docs/planning/premature-features-audit.md` terhapus di working tree — putuskan apakah dihapus permanen atau diganti ringkasan backlog ini.

---

## 4. Aturan Kerja & Commit

- Setiap perubahan backend/frontend wajib lulus `cargo test --workspace`, `cd packages/sdk && bun test && bun run typecheck`, dan `bun run build:web` sebelum commit.
- Selalu konfirmasi ke pemilik proyek sebelum menjalankan `git commit` di akhir sesi.
