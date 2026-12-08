# Tertaut v3.0 — Arsitektur Sistem, Skema DB, & Referensi Endpoint

## 1. Struktur Monorepo

- `crates/tertaut-core`: Shared pure-Rust library (Ed25519 sign/verify, JSON/MessagePack lease, HWID `SHA-256` portabel + `blake3`, air-gapped `TAUT-REQ`/`TAUT-RES`, local-first metering).
- `crates/tertaut-server`: Axum HTTP server + SQLx Postgres + `better-auth.rs` + static serving `dist/`.
- `crates/tertaut-sdk`: Official native Rust SDK (`crates.io` & Tauri).
- `web/`: Frontend tunggal Astro + Vue 3 (SSG public pages + Vue SPA `/login` & `/dashboard`).
- `packages/sdk`: TypeScript/JS SDK (`@tertaut/sdk`).
- `docs/`: Dokumentasi VitePress & perencanaan (`docs/planning/`).

## 2. Skema Database (`crates/tertaut-server/migrations/0001_tertaut_v3_upgrade.sql`)

- `product_signing_keys`: Ed25519 keypair per `app_id`.
- `licenses` (extended): `license_type` (`node_locked`, `floating`, `perpetual_fallback`, `domain_bound`, `server_bound`, `hardware_feature`), `maintenance_expires_at`, `grace_period_days`, `domain_binding`, `imported_from`.
- `usage_metering_records`: Idempotent batch metering (`event_id` unique).
- `billing_connectors` & `billing_webhook_events`: Konfigurasi & deduplikasi webhook Dual-Track.
- `package_proxy_upstreams`: Upstream `npm`, `cargo`, `composer`, `docker`, `github`.
- `reseller_orgs`: Sub-organisasi reseller multi-tier.
- `custom_domains`: Domain kustom portal + token verifikasi DNS.
- `portal_magic_links`: Token login tanpa password untuk Customer Portal.
- `immutable_audit_logs`: Log append-only (`blake3` hash-chained + trigger anti-UPDATE/DELETE).
- `customers`, `entitlements`, `offering_entitlements`, `customer_entitlements` (Migrasi `0013_customers_entitlements_core.sql`): Profil Customer 360 berbasis `email` (+ alias `external_user_id`), definisi hak akses fitur, mapping `product_prices` → `entitlements`, dan status aktif/revoked yang tersinkronisasi dari webhook & lease TTL.

## 3. Endpoint Utama `tertaut-server` (Port `3000`)

| Method & Path                                                        | Fungsi                                                                                   |
| :------------------------------------------------------------------- | :--------------------------------------------------------------------------------------- |
| `GET /health`                                                        | Healthcheck database & server                                                            |
| `ALL /api/auth/*`                                                    | Autentikasi `better-auth.rs`                                                             |
| `GET / POST /v1/products`                                            | Daftar & buat produk baru (dengan kuota `PlanTier`)                                      |
| `GET /v1/products/{app_id}/public-key`                               | Ambil Ed25519 public key produk                                                          |
| `GET / POST /v1/licenses`                                            | Daftar & terbitkan lisensi baru                                                          |
| `POST /v1/licenses/{id}/revoke`                                      | Cabut lisensi aktif                                                                      |
| `POST /v1/licenses/activate`                                         | Aktivasi perangkat + terbitkan `SignedLicenseLease`                                      |
| `POST /v1/licenses/floating/heartbeat`                               | Concurrency lease floating license (TTL)                                                 |
| `POST /v1/licenses/airgap/exchange`                                  | Tukar `TAUT-REQ-...` menjadi `TAUT-RES-...`                                              |
| `POST /v1/metering/sync`                                             | Sinkronisasi batch local-first usage metering                                            |
| `POST /v1/portal/magic-link` & `/verify`                             | Login Customer Portal                                                                    |
| `DELETE /v1/portal/activations/{id}`                                 | Lepas ikatan HWID mandiri                                                                |
| `GET / POST /v1/reseller/orgs`                                       | Manajemen reseller multi-tier                                                            |
| `GET / POST /v1/domains`                                             | Registrasi custom domain portal                                                          |
| `POST /v1/webhooks/{provider}/{app_id}`                              | Webhook Dual-Track (`mayar`, `xendit`, `midtrans`, `stripe`, `polar`, `paddle`, `creem`) |
| `POST /v1/migrator/import`                                           | Impor 1-klik (`lemon_squeezy`, `polar`, `keygen`) tanpa ganti kunci                      |
| `GET /proxy/{ecosystem}/{app_id}/{*subpath}`                         | License-Gated Package Proxy (`npm`, `cargo`, `composer`, `docker`, `github`)             |
| `GET /v1/audit-logs`                                                 | Baca immutable audit log                                                                 |
| `GET / POST /v1/products/{app_id}/entitlements`                      | Daftar & buat definisi entitlement produk                                                |
| `GET / POST /v1/products/{app_id}/offerings/{price_id}/entitlements` | Mapping plan harga (`product_prices`) ke entitlement                                     |
| `GET / POST /v1/products/{app_id}/customers`                         | Daftar & upsert Customer 360 (`email` + `externalUserId`)                                |
| `GET /v1/customers/{email_or_id}/entitlements`                       | Endpoint SDK Customer 360 (active entitlements, saldo kredit, linked licenses)           |

## 4. Deployment VPS (GHCR)

- Build & push otomatis via `.github/workflows/docker-publish.yml` ke `ghcr.io/crediblemark-official/tertaut.com:latest`.
- Di VPS, `docker-compose.yml` menjalankan **1 container** (`tertaut_app`) yang terhubung ke PostgreSQL eksternal melalui `DATABASE_URL`.
