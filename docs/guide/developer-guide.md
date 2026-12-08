# Panduan Fitur & Integrasi Developer — Tertaut v3.0

Dokumentasi Arsitektur, Kriptografi Lisensi, Struktur Dashboard, Alur Komersial, dan Implementasi SDK.

## 1. Gambaran Umum Arsitektur Tertaut

Tertaut adalah platform **Unified Licensing, Entitlement & MoR (Merchant of Record) Connector** yang dibangun di atas tiga lapisan modular:

- **Lapisan Komersial (Hosted Checkout, Multi-Plan & Payment Connector):** Halaman kasir `/pay/?app={app_id}`, paket harga & kupon diskon, settlement ledger, payout, serta webhook pembayaran lokal (`mayar`, `xendit`, `midtrans`) dan MoR global (`stripe`, `polar`, `paddle`, `creem`). Pembuatan sesi checkout langsung dari server mendukung `xendit`, `mayar`, dan `stripe`.
- **Lapisan Inti (Tertaut Core & Ed25519 Signer):** Pengelolaan lisensi, batas perangkat HWID/domain, floating seat, air-gap, prepaid credit wallet, pembaruan versi (Releases & Updater), outbound webhook HMAC, dan engine kriptografi Ed25519.
- **Lapisan Klien (SDK Multi-Bahasa & Package Proxy):** Pustaka ringan untuk TypeScript/JS, Rust/Tauri, Python, JVM/Android, Go, C#/.NET, Swift, C++17, serta proxy paket privat (`npm`, `Composer`, `Cargo`, `Docker`, `GitHub`).

| Lapisan Arsitektur | Komponen Utama              | Protokol / Standar          | Fungsi Utama                                                                           |
| :----------------- | :-------------------------- | :-------------------------- | :------------------------------------------------------------------------------------- |
| Komersial          | Checkout & MoR Connector    | Webhook HMAC, HTTPS REST    | Pembayaran multi-plan/kupon, settlement ledger, penerbitan & pencabutan lisensi        |
| Inti               | Core & Cryptographic Signer | Ed25519, Asymmetric Keypair | Validasi entitlement, HWID/seat guard, updater maintenance check, dan signing lease    |
| Klien              | Native SDK & Package Proxy  | In-memory verify, HTTP API  | Verifikasi tanda tangan lokal (`<1 ms`), metering lokal, air-gap, & package gatekeeper |

---

## 2. Struktur Menu Dashboard (Licensing-First IA)

### Menu Global

- **Produk:** Daftar workspace produk dan tombol **+ Produk Baru**.
- **Pesanan:** Riwayat transaksi dan lisensi yang terbit lintas produk.
- **Payout:** Ringkasan settlement ledger, konektor MoR, dan permintaan penarikan saldo.
- **Akun & Billing:** Info paket langganan (`Free`, `Indie Pro`, `Scale`, `Enterprise`), kuota aktivasi, dan manajemen sesi.

### Menu Workspace Produk (`/dashboard/p/{appId}/...`)

1. **Ringkasan:** Strip KPI, **Simulator Pembelian Sandbox**, kartu **Kredensial Developer** terpadu (`App ID`, `Ed25519 Public Key`, `S2S API Key` preview + rotasi + `Salin .env`), dan **SDK Quickstart** interaktif 5 bahasa.
2. **Lisensi:**
   - _Kunci & Perangkat_ (terbitkan, cabut, perpanjang, kelola aktivasi HWID)
   - _Air-Gap & Signing Key_ (tukar `TAUT-REQ`/`TAUT-RES` & rotasi Ed25519 key)
   - _Metering & Kredit_ (log pemakaian & **Prepaid Credit Wallets** `topup`/`debit`)
   - _Reseller & Seat_ (alokasi kuota seat reseller B2B)
3. **Harga & Kupon:** Manajemen paket harga bertingkat (`product_prices`) dan kupon diskon (`product_coupons`) untuk Hosted Checkout.
4. **Distribusi & Webhook:**
   - _Payment Webhook_ (konektor Mayar, Xendit, Midtrans, Stripe, Polar, Paddle, Creem)
   - _Outbound Webhook_ (`BETA` — kirim event HMAC ke server Anda, lengkap dengan delivery log & tombol uji coba)
   - _Package Proxy_ (`npm`, `Composer`, `Cargo`, `Docker`, `GitHub`)
   - _Releases & Updater_ (`BETA` — kelola versi rilis dan proteksi update berdasarkan masa maintenance lisensi)
5. **Pengaturan:**
   - _Umum & Harga Default_ (ubah nama, harga default, tipe aplikasi, atau hapus produk)
   - _Impor / Migrator_ (impor lisensi legacy via JSON/CSV atau tarik dari Keygen/Polar/LemonSqueezy)
   - _Custom Domain_ (daftarkan domain portal/checkout kustom & verifikasi DNS TXT)
   - _Audit Log_ (riwayat aktivitas & verifikasi hash-chain)
   - _SAML & SCIM_ (`LAB` — metadata SP SAML 2.0 & bearer token SCIM)

---

## 3. Fitur Teknis Utama

### A. Validasi Offline-First dengan Ed25519 Signed Lease

1. **Aktivasi Online (`POST /v1/licenses/activate`):** Client mengirim `licenseKey` dan `hwidHash`. Server memvalidasi kuota slot dan mengembalikan `signedLease` bertanda tangan Ed25519.
2. **Verifikasi Lokal (`<1 ms`):** SDK memverifikasi tanda tangan dengan **Ed25519 Public Key** (`TERTAUT_PUBLIC_KEY`) tanpa panggilan jaringan, lengkap dengan dukungan _grace period_.
3. **Air-Gapped (`POST /v1/licenses/airgap/exchange`):** Pertukaran file challenge `TAUT-REQ` menjadi sertifikat `TAUT-RES` untuk mesin tanpa akses internet.

### B. Releases & Updater (Maintenance-Gated)

Vendor mengunggah metadata rilis (`version`, `platform`, `artifactUrl`, `sha256`, `requiresActiveMaintenance`) dari tab **Distribusi & Webhook → Releases & Updater**. Aplikasi client mengecek pembaruan melalui `GET /v1/releases/{app_id}/check?platform=...&currentVersion=...&licenseKey=...`. Jika `requiresActiveMaintenance` aktif, server memastikan status lisensi `ACTIVE` dan `maintenance_expires_at` / `expires_at` belum terlewati sebelum mengirim URL unduhan.

### C. Outbound Webhooks & Settlement

Saat lisensi diterbitkan, diaktivasi, atau dicabut, Tertaut mendispatch payload JSON bertanda tangan **HMAC-SHA256** ke endpoint eksternal Anda secara asinkron dengan pencatatan status pengiriman di `outbound_webhook_deliveries`.

---

## 4. Integrasi Cepat (4 Langkah)

1. **Ambil Kredensial:** Buka **Workspace Produk → Ringkasan → Kredensial Developer** dan salin `App ID`, `Ed25519 Public Key`, dan (bila memakai S2S) `S2S Secret API Key`.
2. **Hubungkan Pembayaran:** Aktifkan Hosted Checkout (`/pay/?app={app_id}`) atau pasang webhook `/v1/webhooks/{provider}/{app_id}`.
3. **Pasang SDK di Client:** Panggil `POST /v1/licenses/activate` sekali saat aktivasi, simpan `signedLease`, dan verifikasi offline pada setiap startup.
4. **Otomasi Backend S2S (Opsional):**

```http
POST /v1/licenses/issue
Authorization: Bearer tt_live_xxxxxxxxxxxx
Content-Type: application/json

{
  "appId": "app_studio_pro",
  "customerEmail": "pembeli@mail.com",
  "licenseType": "node_locked",
  "maxSeats": 2,
  "maintenanceDays": 365
}
```
