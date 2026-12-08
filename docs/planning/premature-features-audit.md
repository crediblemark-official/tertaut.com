# Audit Fitur Premature — Tertaut

> Tanggal audit: 7 Desember 2026
> Lingkup: `crates/tertaut-server`, `crates/tertaut-core`, `crates/tertaut-sdk`, `packages/*`, `web/`, `deploy/`, `examples/`, dokumentasi.
> Metode: pembacaan kode backend, service layer, route, panel dashboard, SDK multi-bahasa, chart deployment, serta perbandingan klaim `README.md`, `docs/`, dan `docs/planning/development-plan.md`.

Tidak ditemukan penanda `TODO`/`FIXME`/`unimplemented`. Ketidakmatangan tersembunyi di logika dan label UI.

## Ringkasan

Ada dua kenyataan yang saling bertentangan:

- **UI sudah jujur** memberi label `BETA`/`LAB` — `web/src/app/views/DashboardView.vue:68,75,81,83,91` dan `web/src/app/components/dashboard/EnterpriseLabPanel.vue:25,34,43,49,52`.
- **Dokumentasi mengklaim selesai total** — `README.md:4` ("Semua fase F0–F6 SELESAI, 387/387 test") dan `docs/planning/development-plan.md:19-57` mencentang semua item, termasuk "endpoint SAML/SCIM".

Sebagian besar temuan adalah fitur yang **sudah tampil di dashboard tetapi belum berfungsi penuh**. Pendalaman ke `packages/*`, `examples/`, dan `deploy/` menambah satu pola lain: **SDK dan quickstart memakai kontrak API yang sudah tidak ada** di server Rust saat ini.

---

## Prioritas Tinggi — Berbahaya bila dianggap produksi

### 1. SAML SSO & SCIM masih `LAB`

- `crates/tertaut-server/src/routes/enterprise.rs:315` mengembalikan `"status": "LAB"`; metadata `enterprise.rs:267` berkomentar `(LAB)`.
- ACS URL `/api/auth/sso/saml2/callback` (`enterprise.rs:270,317`) **tidak punya handler** — `crates/tertaut-server/src/auth.rs:136-137` hanya memasang `EmailPasswordPlugin` + `SessionManagementPlugin`, tidak ada SAML/OAuth.
- SCIM hanya menulis ke tabel direktori `scim_directory_users` (`enterprise.rs:430-571`); **tidak membuat user auth, tidak menyentuh RBAC/login**, sehingga provisioning SCIM tidak berefek ke akses nyata.

### 2. Payout tidak benar-benar mengirim uang

- `crates/tertaut-server/src/routes/billing.rs:1549-1563` (`handle_request_payout`) hanya `INSERT INTO payout_requests ... 'PENDING'`.
- Tidak ada eksekusi transfer/disbursement, tidak ada approval/processor, tidak ada integrasi bank/USDC. Menu "Payout" hanya mencatat permintaan.

### 3. Credit Wallets tidak terhubung ke metering / pembayaran

- Top-up wallet bisa dilakukan builder tanpa transaksi pembayaran apa pun (`billing.rs:1624-1653`).
- `sync_metering_batch` (`crates/tertaut-server/src/services/licensing.rs:550-611`) hanya menyimpan `usage_metering_records`; **tidak mengurangi saldo `credit_wallets`**. "Metering & Kredit" belum saling terhubung.

### 4. Klaim multi-gateway billing tidak sesuai implementasi

- Enum mendukung `polar`, `paddle`, `creem` (`crates/tertaut-server/src/services/billing_connectors.rs:31-33`), tetapi verifikasi signature hanya Xendit/Stripe/Midtrans; sisanya `_ => false` (`billing_connectors.rs:146`). Webhook Polar/Paddle/Creem hanya lolos lewat header custom `x-tertaut-signature`.
- Pembuatan checkout hanya mendukung `xendit`, `mayar`, `stripe` (`billing.rs:1152-1244`).
- `development-plan.md:27` mengklaim ketujuh provider dengan "HMAC verification + auto-issue/auto-revoke".

### 5. Auto-issue lisensi dari webhook di-hardcode

- `billing_connectors.rs:296-297` menerbitkan lisensi dengan `max_seats = 3` dan `license_type = 'node_locked'` hardcoded, mengabaikan paket/harga yang dibeli.
- `issue_license` juga default `max_seats=3` dan `features: {pro:true}` (`licensing.rs:897-906`).

---

## Prioritas Sedang — Sudah berlabel BETA, fungsional terbatas

### 6. Outbound Webhooks [BETA] — retry tidak durable

- Hanya retry inline 3x (`crates/tertaut-server/src/services/outbound_webhooks.rs:109,138-139`) dan dikirim fire-and-forget `tokio::spawn` (`outbound_webhooks.rs:29`). Tidak ada outbox durable; event hilang bila proses mati.

### 7. Releases & Auto-Updater [BETA] — tanpa hosting/signing

- Hanya menyimpan `artifact_url` eksternal + `sha256` opsional (`enterprise.rs:640-665`); tidak ada upload artifact, signing, atau delivery. Pengecekan update hanya query terbaru per platform (`enterprise.rs:698-764`).

### 8. Migrator — "best effort" dan data palsu

- Maksimal 10 halaman (`crates/tertaut-server/src/services/migrator.rs:155`).
- Email pelanggan yang tidak tersedia diganti `migrated+{source}@tertaut.local` (`migrator.rs:226`), bukan data asli. Klaim "tanpa ganti kunci" di `development-plan.md:28` perlu diverifikasi.

### 9. Package Proxy — GET-only, buffer 50 MB di memori

- Hanya `http.get()` (`crates/tertaut-server/src/services/package_proxy.rs:217`); tidak ada HEAD/range/streaming ke klien.
- Menahan seluruh body hingga 50 MB di memori sebelum merespons (`package_proxy.rs:13,243-267`). Satu upstream per ekosistem (`package_proxy.rs:178-185`).

### 10. White-label / Custom Domain belum benar-benar white-label

- Verifikasi domain hanya cek TXT via Cloudflare DoH (`crates/tertaut-server/src/routes/portal.rs:390-446`). Tidak ada provisioning TLS atau routing host untuk menyajikan portal di domain pelanggan — hanya deteksi `Host` header (`portal.rs:112-139`).
- UI menjual "White-label Customer Portal & Checkout di domain Anda sendiri tanpa biaya tambahan" (`web/src/app/components/dashboard/ResellersDomainsPanel.vue:405`).

### 11. Reseller — hanya API kuota, tanpa portal/komisi

- `handle_create_reseller` / `handle_reseller_issue` hanya menaikkan `used_seats` lalu menerbitkan lisensi (`enterprise.rs:127-225`). Tidak ada login reseller, portal, atau perhitungan komisi, meski tier `reseller_portal` ditegakkan (`enterprise.rs:134`).

### 12. Email transaksional bisa gagal senyap

- Bila `RESEND_API_KEY` tidak diset, `send_license_delivery_email` mengembalikan `Ok(false)` tanpa error (`crates/tertaut-server/src/services/email.rs:12-18`). Pengiriman lisensi/magic-link bisa hilang tanpa terlihat di produksi.

---

## Prioritas Rendah — Batasan desain / rapuh

- **Pemetaan tier rapuh**: `vendor_subscriptions.user_id = builder_id::text` (`crates/tertaut-server/src/services/tier_guard.rs:61-63,83`), mengandalkan konvensi string yang mudah meleset.
- **Audit chain**: verifikasi hanya 5000 baris terakhir (`crates/tertaut-server/src/services/audit.rs:157`) dan memakai advisory lock global (`audit.rs:43`), jadi tidak bisa membuktikan integritas seluruh riwayat.
- **Sandbox vs produksi**: instant checkout hanya aktif di sandbox (`billing.rs:1284-1288`); di produksi tanpa gateway live, checkout gagal dengan pesan `billing.rs:1263`.
- **Dokumentasi usang**: `README.md:4,18` menyebut `bun test 387/387` dan struktur `src/` Bun/Elysia, padahal workspace sekarang Rust (`crates/`) + `web/`, dengan 1 file integrasi test (`crates/tertaut-server/tests/api_integration.rs`) dan ~14 atribut test di seluruh workspace.

---

## Temuan Pendalaman — SDK, Dokumentasi & Deployment

### 13. `@tertaut/sdk` menargetkan API lama `/api/v1/*` — Prioritas Tinggi

- Semua modul SDK memanggil `/api/v1/...`: `packages/sdk/src/modules/checkout.ts:33,82,93,108,128`, `licensing.ts:59,73,113,126,137,377,409,437`, `s2s.ts:46-124`.
- Router server hanya menyediakan `/v1/...` dan `/api/auth/*` (`crates/tertaut-server/src/routes/mod.rs:29-208`). Tidak ada rewrite `/api/v1`.
- Sebagian endpoint SDK bahkan tidak ada di `/v1`: `checkout/status/{id}`, `checkout/channels`, `sandbox/simulate-payment`, `licensing/validate|verify|deactivate|heartbeat`, seluruh namespace `/s2s/*`, `/.well-known/jwks.json`, dan `licensing/verify-offline-token`.
- Artinya paket npm yang dipublikasikan tidak bisa dipakai terhadap server di repo ini; hanya `verifyEd25519LeaseOffline` (fungsi murni) yang berjalan.
- Tidak ada test kontrak SDK↔server. Test SDK hanya verifikasi offline (`packages/sdk/test/offlineEd25519.test.ts`).

### 14. Quickstart di website tidak bisa dijalankan apa adanya — Prioritas Tinggi

- `web/src/app/components/DocsIsland.vue:52-83` memakai path yang salah:
  - `/v1/floating/heartbeat` → seharusnya `/v1/licenses/floating/heartbeat`
  - `/v1/floating/release` → `/v1/licenses/floating/release`
  - `/v1/airgap/exchange` → `/v1/licenses/airgap/exchange`
  - `/v1/webhooks/{provider}` → `/v1/webhooks/{provider}/{app_id}`
  - Menyebut Duitku/LemonSqueezy, padahal `BillingProvider` hanya mayar/xendit/midtrans/stripe/polar/paddle/creem (`billing_connectors.rs:14-35`).
- Snippet mengirim `appId` + `hwid` dan membaca `lease` (`DocsIsland.vue:133-147,157-166,174-184,203-216,222-238`), sedangkan `ActivateRequest` memakai `licenseKey`, `hwidHash`, `domain`, `deviceName`, `format` dan merespons `signedLease` (`services/licensing.rs:18-36`).
- Karena serde mengabaikan field tak dikenal, `hwid` tidak error tetapi **diabaikan**; aktivasi jadi tidak terikat HWID dan tidak memakai seat (`licensing.rs:244` hanya memproses `hwid_hash`).
- Snippet Rust/Python/Go memanggil API yang tidak ada: free function `verify_offline`, `verify_lease_offline`, dan `sdk.VerifyOffline`; aktualnya method `TertautClient::verify_offline`, `verify_ed25519_lease_offline`, dan `VerifyLeaseOfflineJSON` (`packages/sdk-go/tertaut.go:22-36`).
- `pip install tertaut-sdk httpx pynacl` (`DocsIsland.vue:41`) tidak cocok: dependency sebenarnya `cryptography`, dan tidak ada workflow publish PyPI.

### 15. "Offline token" & JWKS tidak pernah ada di server — Prioritas Tinggi

- README SDK menjual `verifyOfflineToken()` dengan rotasi token dan `/.well-known/jwks.json` (`packages/sdk/README.md:85-99`), implementasinya ada di `licensing.ts:376-417` dan `utils/crypto.ts`.
- Server tidak punya route JWKS, tidak menerbitkan JWT/offline token, dan tidak punya endpoint `verify-offline-token`; pencarian `jwks`/`offline_token` di `crates/` tidak menemukan apa pun.
- Akibatnya fallback offline `licensing.check()` (`licensing.ts:339-360`) dan `verifyOfflineToken()` tidak punya sumber token yang sah.

### 16. Lease air-gap hanya MessagePack, SDK JSON tidak bisa verifikasi — Prioritas Sedang

- `airgap_exchange` memaksa `format: MessagePack` (`services/licensing.rs:536`).
- Verifier TS/Python/JVM menolak format selain `"json"`: `offlineEd25519.ts:58-60`, `packages/sdk-python/tertaut/client.py:71-72`, `TertautOfflineVerifier.java:42-44`.
- Jadi lisensi hasil air-gap tidak bisa diverifikasi SDK tersebut, meski dokumen menjual air-gap sebagai fitur lintas platform. Hanya Rust/FFI/Tauri yang bisa.

### 17. HWID tiap SDK berbeda algoritma — Prioritas Sedang

- Rust: BLAKE3 atas sinyal hardware + salt product (`crates/tertaut-core/src/hwid.rs:31-75`).
- Python: BLAKE2b atas product_id + OS + arsitektur + hostname + machine-id (`packages/sdk-python/tertaut/client.py:116-137`).
- JVM: SHA-256 atas product_id + OS + arsitektur + `deviceSeed` (`packages/sdk-jvm/src/com/tertaut/sdk/TertautClient.java:30-44`).
- Tidak ada HWID yang sama antar-SDK; lisensi yang diaktifkan lewat Python akan ditolak bila diverifikasi klien Rust di mesin yang sama, dan sebaliknya. Dokumen menyiratkan fingerprint perangkat yang seragam (`docs/api/sdk.md:3-21`).

### 18. Wrapper FFI & publikasi SDK belum lengkap — Prioritas Rendah–Sedang

- C#/.NET, Go, Swift, dan C++ hanya mengekspos fingerprint + verifikasi offline; tidak ada aktivasi/metering seperti kesan klaim `docs/api/sdk.md:3` (`TertautClient.cs:36-45`, `tertaut.go:12-36`, `TertautClient.swift:13-34`, `tertaut.hpp`).
- Hanya `@tertaut/sdk` yang punya workflow publish (`.github/workflows/publish-sdk.yml`); tidak ada publish PyPI/Maven/NuGet/Go module, padahal dokumen memberi perintah `pip install` dan `go get`.
- `packages/sdk-python` menyimpan `__pycache__/*.pyc` yang ter-track di git.

### 19. Helm chart "Enterprise Self-Hosted" belum bisa dipakai langsung — Prioritas Sedang

- `deploy/helm/tertaut/templates/` hanya berisi `deployment.yaml`. Deployment merujuk Secret <code v-pre>{{ .Release.Name }}-tertaut-secret</code> (`deployment.yaml:28-37`), tetapi chart tidak membuat Secret tersebut.
- `values.yaml:17-20` mendefinisikan `secrets.*`, dan `RESEND_API_KEY` tidak pernah dipakai template; tidak ada Ingress/ConfigMap.
- Konsekuensi: `helm install` menghasilkan pod `CreateContainerConfigError` sampai Secret dibuat manual; email tetap no-op karena `RESEND_API_KEY` tidak di-inject.
- Klaim "Helm Chart + endpoint SAML/SCIM" di `development-plan.md:57` belum mencerminkan paket yang bisa dipakai.

### 20. Contoh Tauri & plugin guest-js belum runnable — Prioritas Rendah

- `examples/tauri-vue-tertaut` hanya berisi `README.md`, `src/App.vue`, `src-tauri/Cargo.toml`, dan `src-tauri/src/main.rs`; tidak ada `tauri.conf.json`, `package.json`, atau `index.html`, sehingga `cargo run`/`generate_context!()` gagal.
- `crates/tauri-plugin-tertaut` tidak punya `build.rs`, folder `permissions/`, atau `guest-js/package.json`; `guest-js/index.ts` belum bisa dikonsumsi sebagai paket npm dan ACL plugin Tauri v2 belum didefinisikan.
- `development-plan.md:50,56` menandai keduanya selesai.

### 21. Env manifest tidak sinkron dengan kode — Prioritas Rendah

- Server membaca `APP_ENV`/`RUST_ENV`, `CORS_ALLOWED_ORIGINS`, `TERTAUT_API_KEY`, dan `TERTAUT_SANDBOX_MODE` (`config.rs:26-33,63-93`) yang tidak ada di `config/env.manifest.json`.
- Manifest mencantumkan `HWID_SALT`, `LICENSE_SIGNING_PRIVATE_KEY_BASE64`, `UPSTASH_REDIS_REST_*`, dan `XENDIT_*` yang tidak dibaca kode server (sisa arsitektur Bun/Elysia).
- `.env.example` masih memuat variabel legacy yang sama.

### 22. README masih menjelaskan stack lama — Prioritas Rendah

- `README.md:130-160` memerintahkan `bun run db:migrate` (Drizzle), `bun run dev`, dan Swagger di `:8081/swagger`; server Rust tidak punya Swagger/OpenAPI dan migrasi berjalan otomatis via SQLx (`main.rs:70`).
- Ini sudah disebut di temuan 91, tetapi contoh perintahnya spesifik dan menyesatkan.

---

## Temuan Pendalaman Lanjutan — Billing SaaS, Keamanan & Test

### 23. Paket berbayar SaaS tidak pernah benar-benar aktif — Prioritas Tinggi

- `vendor_subscriptions` hanya ditulis oleh `handle_update_account_plan` (`billing.rs:413-448`), dan endpoint itu menolak semua tier non-free saat bukan sandbox (`billing.rs:427-431`).
- Tidak ada webhook/checkout yang meng-update `vendor_subscriptions`; pencarian hanya menemukan lima referensi (get, insert, `tier_guard` select/join).
- Akibatnya di produksi semua vendor tertahan di tier `free` (1 produk, 250 aktivasi, tanpa floating/airgap/custom domain/reseller) kecuali diubah manual di database.
- Halaman harga menjual paket $29/$99/$399, tetapi tidak ada alur pembelian langganan (Stripe/Polar subscription) yang menaikkan tier.

### 24. `docs/guide/integration-recipes.md` mendokumentasikan API checkout fiktif — Prioritas Tinggi

- Seluruh resep "copy-paste ready" memakai `POST https://tertaut.com/api/v1/checkout/session` dengan body `amount`, `redirectUrl`, `metadata`, `grantDays`, `customerName` dan mengharapkan `hostedPayUrl`, `transactionId`, `ticket`, `qrDataUrl`, serta `paymentCode`.
- Server hanya punya `POST /v1/checkout/session` dengan body `appId`, `customerEmail`, `priceId`, `currency`, `quantity`, `customAmount`, `couponCode`, `paymentMethod`, `overrideAmountCents`, dan hanya mengembalikan `checkoutUrl` (`billing.rs:1081-1260`).
- `GET /api/v1/checkout/status/:txId`, namespace `/api/v1/s2s/*`, dan `scripts/tertaut-s2s.ts` (folder `scripts/` tidak ada) juga tidak eksis. Alur polling status, QR/VA in-app, dan nominal dinamis via secret key tidak bisa dijalankan.
- `docs/guide/developer-guide.md:9,38,44` dan `getting-started.md:49` menyebut provider `duitku`/`Gumroad`; enum server tidak punya Duitku dan migrator memakai Polar, bukan Gumroad.

### 25. Webhook dapat diterima tanpa signature saat secret kosong — Prioritas Sedang–Tinggi

- `handle_billing_webhook` hanya memverifikasi bila `webhook_secret` non-empty (`billing.rs:55-60`). Connector dapat disimpan dengan secret kosong, sehingga `/v1/webhooks/{provider}/{app_id}` memproses payload tanpa autentikasi — siapa pun bisa memicu penerbitan atau pencabutan lisensi untuk `app_id` yang diketahui.
- Polar/Paddle/Creem selalu mengembalikan `false` di `verify_provider_webhook_signature` (`billing_connectors.rs:134-147`); bila secret diisi, webhook mereka selalu ditolak.

### 26. Saldo kredit bisa dicetak/dikuras tanpa pembayaran — Prioritas Sedang

- `POST /v1/wallets/topup` dan `/v1/wallets/debit` hanya membutuhkan sesi vendor + kepemilikan produk, lalu langsung menambah/mengurangi `balance_credits` (`billing.rs:1624-1684`).
- Tidak ada keterkaitan ke payment/ledger, tidak ada audit log, dan tidak ada idempotency key; `credits_grant` dari checkout juga hanya menambah saldo tanpa catatan ledger (`billing.rs:1374-1395`).

### 27. Klaim marketing melebihi implementasi — Prioritas Sedang

- `web/src/pages/pricing.astro`: paket berbayar tidak dapat dibeli (lihat temuan 23); "SLA 99,99%" tidak punya mekanisme; SAML/SCIM memang sudah diberi label "(Lab)".
- `web/src/pages/index.astro:64`: "Validasi sewa terenkripsi JSON/MessagePack" — verifier TS/Python/JVM hanya menerima JSON.
- `web/src/pages/index.astro:143`: "SAML SSO, & Docker/Helm self-hosted" — chart Helm belum lengkap (temuan 19).
- `docs/reference/demo-checkout.md` menyatakan sandbox checkout "memicu Outbound Webhook", padahal `handle_hosted_checkout_complete` tidak memanggil `dispatch_outbound_event` (hanya `handle_billing_webhook` di `billing.rs:100,110`).

### 28. Konfigurasi legacy masih dipublikasikan — Prioritas Rendah–Sedang

- `.env.example` memuat `JWT_SECRET=tertaut_super_secret_jwt_key_at_least_32_characters_long`, `VAULT_ENCRYPTION_KEY`, `ADMIN_EMAIL/PASSWORD`, `GOOGLE_CLIENT_ID/SECRET`, `XENDIT_*`, `UPSTASH_*`, dan `STRICT_SECRETS` yang tidak dibaca server Rust (`config.rs:26-93`). Operator bisa mengira autentikasi Google, Xendit, atau bootstrap admin sudah aktif.
- `docker-compose.yml` meneruskan variabel yang sama, dan `docker-compose.dev.yml` meng-hardcode password Postgres `doaayyjfjvbd1ml1` di file yang di-track git.

### 29. Rilis/auto-updater tidak ditandatangani — Prioritas Rendah–Sedang

- `handle_check_release_update` hanya membandingkan semver dan mengembalikan `artifactUrl`/`sha256` tanpa signature (`enterprise.rs:698-760`).
- Tidak ada format `latest.json` (Tauri/Sparkle), tidak ada signing key rilis, dan tidak ada endpoint upload artefak—hanya URL eksternal. Klaim "Releases/Updater" di `development-plan.md` terlalu kuat.

### 30. Integration test diam-diam di-skip di CI — Prioritas Sedang

- Hanya ada satu integration test (`crates/tertaut-server/tests/api_integration.rs:59`), dan test itu `return` tanpa gagal bila Postgres tidak terjangkau (`:61-64`).
- Workflow CI tidak menyediakan service Postgres (`.github/workflows/ci.yml` hanya `cargo test --workspace`), sehingga satu-satunya test end-to-end selalu "lulus" dengan skip. CI saat ini efektif hanya menjalankan unit test dan build web/docs.
- Tidak ada `cargo clippy`/`cargo fmt --check` di CI.

---

## Kesimpulan

Fitur yang benar-benar **premature**:

1. `@tertaut/sdk` — menargetkan `/api/v1/*` yang tidak ada dan banyak endpoint yang belum diimplementasikan server.
2. Quickstart `DocsIsland` — path, field request/response, dan nama fungsi SDK salah; aktivasi bisa lolos tanpa HWID binding.
3. Offline token & JWKS — diiklankan SDK, tidak ada penerbit/route di server.
4. Langganan SaaS berbayar — tier tidak pernah dinaikkan oleh pembayaran; paket $29/$99/$399 tidak bisa dibeli.
5. `docs/guide/integration-recipes.md` — seluruh API checkout transaksional (`hostedPayUrl`, `ticket`, `transactionId`, `checkout/status`, S2S) tidak ada di server.
6. SAML/SCIM
7. Payout nyata (disbursement)
8. Integrasi Credit Wallet ↔ Metering
9. Provider Polar/Paddle/Creem (dan Duitku/LemonSqueezy yang disebut dokumentasi)
10. White-label domain (TLS/hosting)

Fitur yang **setengah jalan** (sebagian berlabel BETA):

- Outbound Webhooks
- Releases/Updater
- Migrator
- Package Proxy
- Reseller
- Air-gap lintas SDK (MessagePack vs verifier JSON)
- HWID lintas SDK (BLAKE3 vs BLAKE2b vs SHA-256)
- Helm chart self-hosted (Secret/Ingress belum lengkap)
- Contoh Tauri & guest-js plugin (belum runnable/dipublikasikan)
- Wrapper FFI .NET/Go/Swift/C++ (offline-only, belum ada aktivasi/metering)
- Auto-updater rilis (tanpa signature / format updater)
- Wallet kredit topup/debit (tanpa ledger, audit, idempotency)
- Verifikasi webhook (bypass saat secret kosong; Polar/Paddle/Creem selalu gagal)
- Integration test end-to-end (selalu di-skip di CI karena tidak ada Postgres)

## Rekomendasi

- Selaraskan `@tertaut/sdk` ke prefix `/v1` dan endpoint yang benar-benar ada, atau tambahkan route kompatibilitas `/api/v1`. Tambahkan test kontrak SDK↔server agar mismatch tidak lolos CI.
- Perbaiki `DocsIsland.vue` dan `docs/api/sdk.md`: gunakan `hwidHash`/`signedLease`, perbaiki path floating/airgap/webhook, hapus provider dan perintah instalasi yang tidak didukung.
- Implementasikan endpoint checkout status/channels dan offline token/JWKS bila fitur tersebut tetap dijual; jika tidak, hapus dari SDK dan dokumentasi.
- Samakan format lease air-gap (sediakan opsi JSON) dan sepakati satu algoritma HWID lintas bahasa, atau dokumentasikan eksplisit bahwa HWID bersifat per-SDK.
- Lengkapi Helm chart dengan template Secret, Ingress, dan injeksi `RESEND_API_KEY`; rapikan contoh Tauri (`tauri.conf.json`, `package.json`) dan manifest permission plugin.
- Implementasikan alur pembelian langganan SaaS (checkout + webhook yang menulis `vendor_subscriptions`), atau sembunyikan paket berbayar sampai siap.
- Tulis ulang `docs/guide/integration-recipes.md` agar memakai `/v1/checkout/session` yang nyata, atau hapus alur `hostedPayUrl`/`ticket`/`checkout/status` yang tidak ada.
- Wajibkan `webhook_secret` non-empty saat menyimpan connector, dan implementasikan verifikasi Polar/Paddle/Creem atau tolak provider tersebut.
- Kaitkan topup/debit wallet dengan ledger + audit log + idempotency; jangan biarkan saldo berubah tanpa jejak transaksi.
- Tambahkan service Postgres di CI agar integration test benar-benar berjalan (atau tandai `#[ignore]` secara eksplisit), plus `cargo clippy`/`fmt --check`.
- Tandatangani artefak rilis dan sediakan format updater yang bisa dikonsumsi Tauri/Sparkle.
- Bersihkan `.env.example`/`docker-compose*.yml` dari variabel legacy dan jangan hardcode kredensial di file tracked.
- Perbarui `README.md` dan `docs/planning/development-plan.md` agar tidak mengklaim "selesai" untuk item LAB/BETA.
- Pisahkan status jelas antara _API-only_ dan _end-to-end_ pada dokumentasi.
- Prioritaskan SAML/SCIM, payout, dan integrasi wallet-metering bila target pasar enterprise.
