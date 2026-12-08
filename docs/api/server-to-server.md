# Server-to-Server & Control Plane API (v3.0)

Dokumentasi endpoint REST **Tertaut v3.0** (`crates/tertaut-server`) untuk otomasi backend server-to-server, aktivasi klien, multi-plan pricing & checkout, releases & updater, outbound webhooks, prepaid credit wallets, dan Dual-Track MoR.

## Autentikasi

- **Server-to-Server API Key (`POST /v1/licenses/issue`):**
  ```http
  Authorization: Bearer <TERTAUT_API_KEY>
  ```
- **Dashboard / Control Plane Session:** Cookie sesi `better-auth` (`/api/auth/*`).
- **Data Plane Klien (Aktivasi, Floating, Air-Gap, Metering, Check Update):** Endpoint publik dengan validasi kunci lisensi, App ID, & tanda tangan kriptografis **Ed25519**.
- **Webhook Billing:** Verifikasi tanda tangan HMAC / signature provider pada endpoint `/v1/webhooks/{provider}/{app_id}`.

---

## Daftar Endpoint v3.0

### Produk, Kredensial & Harga

| Method             | Endpoint                                    | Autentikasi | Fungsi                                              |
| :----------------- | :------------------------------------------ | :---------- | :-------------------------------------------------- |
| `GET`              | `/health`                                   | Publik      | Status kesehatan server, versi, & mode sandbox      |
| `GET` / `POST`     | `/v1/products`                              | Sesi Vendor | Daftar produk (`apiKeyPreview`) & buat produk baru  |
| `PATCH` / `DELETE` | `/v1/products/{app_id}`                     | Sesi Vendor | Perbarui nama/harga default/tipe atau hapus produk  |
| `GET`              | `/v1/products/{app_id}/public-key`          | Publik      | Ambil Ed25519 Public Key produk (Base64)            |
| `POST`             | `/v1/products/{app_id}/rotate-key`          | Sesi Vendor | Rotasi keypair Ed25519 signing                      |
| `POST`             | `/v1/products/{app_id}/rotate-api-key`      | Sesi Vendor | Terbitkan ulang S2S Secret API Key & cabut key lama |
| `GET` / `POST`     | `/v1/products/{app_id}/prices`              | Sesi Vendor | Daftar & buat paket harga bertingkat (multi-plan)   |
| `DELETE`           | `/v1/products/{app_id}/prices/{price_id}`   | Sesi Vendor | Hapus paket harga tertentu                          |
| `GET` / `POST`     | `/v1/products/{app_id}/coupons`             | Sesi Vendor | Daftar & buat kupon diskon (`PERCENT` / `FIXED`)    |
| `DELETE`           | `/v1/products/{app_id}/coupons/{coupon_id}` | Sesi Vendor | Hapus kupon diskon                                  |

### Lisensi, Aktivasi & Data Plane Klien

| Method         | Endpoint                                                | Autentikasi              | Fungsi                                                        |
| :------------- | :------------------------------------------------------ | :----------------------- | :------------------------------------------------------------ |
| `GET` / `POST` | `/v1/licenses`                                          | Sesi Vendor              | Daftar & terbitkan lisensi dari dashboard                     |
| `POST`         | `/v1/licenses/issue`                                    | Sesi / `TERTAUT_API_KEY` | Terbitkan lisensi secara terprogram (S2S)                     |
| `PATCH`        | `/v1/licenses/{license_id}`                             | Sesi Vendor              | Ubah batas seat, fitur, maintenance, atau tanggal kedaluwarsa |
| `POST`         | `/v1/licenses/{license_id}/revoke`                      | Sesi Vendor              | Cabut lisensi (`REVOKED`)                                     |
| `GET`          | `/v1/licenses/{license_id}/activations`                 | Sesi Vendor              | Daftar perangkat aktif pada lisensi tertentu                  |
| `DELETE`       | `/v1/licenses/{license_id}/activations/{activation_id}` | Sesi Vendor              | Lepaskan perangkat (reset HWID)                               |
| `POST`         | `/v1/licenses/activate`                                 | Publik (Klien)           | Aktivasi perangkat (HWID/domain) & terbitkan `signedLease`    |
| `POST`         | `/v1/licenses/floating/heartbeat`                       | Publik (Klien)           | Perbarui heartbeat concurrent floating seat                   |
| `POST`         | `/v1/licenses/floating/release`                         | Publik (Klien)           | Lepaskan floating seat                                        |
| `POST`         | `/v1/licenses/airgap/exchange`                          | Publik (Klien)           | Tukar challenge `TAUT-REQ` menjadi `TAUT-RES`                 |

### Checkout, Billing, Payout & Dompet Kredit

| Method         | Endpoint                                  | Autentikasi | Fungsi                                                                                       |
| :------------- | :---------------------------------------- | :---------- | :------------------------------------------------------------------------------------------- |
| `GET`          | `/v1/checkout/product/{app_id}`           | Publik      | Metadata produk & paket harga aktif untuk Hosted Checkout                                    |
| `POST`         | `/v1/checkout/validate-coupon`            | Publik      | Hitung diskon & harga akhir untuk kode kupon                                                 |
| `POST`         | `/v1/checkout/session`                    | Publik      | Inisiasi sesi pembayaran Hosted Checkout                                                     |
| `POST`         | `/v1/checkout/complete`                   | Publik      | Selesaikan pembayaran & simulasi sandbox (aktif saat `SANDBOX_MODE=true`)                    |
| `POST`         | `/v1/webhooks/{provider}/{app_id}`        | HMAC/Sig    | Terima webhook `mayar`, `xendit`, `midtrans`, `duitku`, `stripe`, `polar`, `paddle`, `creem` |
| `GET` / `POST` | `/v1/billing-connectors`                  | Sesi Vendor | Kelola secret webhook & track konektor pembayaran                                            |
| `DELETE`       | `/v1/billing-connectors/{provider}`       | Sesi Vendor | Nonaktifkan / hapus konfigurasi konektor                                                     |
| `GET` / `POST` | `/v1/account/plan`                        | Sesi Vendor | Cek & ubah paket langganan (`free`, `indie_pro`, `scale`, `enterprise`)                      |
| `GET`          | `/v1/account/ledger`                      | Sesi Vendor | Histori settlement ledger transaksi                                                          |
| `GET` / `POST` | `/v1/account/payouts`                     | Sesi Vendor | Ringkasan saldo payout & ajukan penarikan dana                                               |
| `GET`          | `/v1/wallets`                             | Sesi Vendor | Daftar saldo kredit prabayar pelanggan                                                       |
| `POST`         | `/v1/wallets/topup` & `/v1/wallets/debit` | Sesi Vendor | Tambah atau kurangi saldo kredit prabayar (`Prepaid Credit Wallets`)                         |

### Distribusi, Metering, Migrator & Enterprise

| Method         | Endpoint                                  | Autentikasi            | Fungsi                                                              |
| :------------- | :---------------------------------------- | :--------------------- | :------------------------------------------------------------------ |
| `GET` / `POST` | `/v1/releases`                            | Sesi Vendor            | Daftar & publikasikan rilis baru (Releases & Updater)               |
| `DELETE`       | `/v1/releases/{release_id}`               | Sesi Vendor            | Hapus metadata rilis tertentu                                       |
| `GET`          | `/v1/releases/{app_id}/check`             | Publik (Klien)         | Cek pembaruan SemVer & validasi maintenance lisensi                 |
| `GET` / `POST` | `/v1/outbound-webhooks`                   | Sesi Vendor            | Daftar & buat outbound webhook HMAC-SHA256                          |
| `GET`          | `/v1/outbound-webhooks/deliveries`        | Sesi Vendor            | Log pengiriman outbound webhook                                     |
| `POST`         | `/v1/outbound-webhooks/{webhook_id}/test` | Sesi Vendor            | Kirim payload test ping ke target URL                               |
| `DELETE`       | `/v1/outbound-webhooks/{webhook_id}`      | Sesi Vendor            | Hapus outbound webhook                                              |
| `POST`         | `/v1/metering/sync`                       | Publik (Klien)         | Sinkronisasi batch metrik pemakaian lokal                           |
| `GET`          | `/v1/metering/summary`                    | Sesi Vendor            | Ringkasan agregat pemakaian per produk                              |
| `GET` / `POST` | `/v1/proxy-upstreams`                     | Sesi Vendor            | Konfigurasi upstream `npm`, `composer`, `cargo`, `docker`, `github` |
| `GET`          | `/proxy/{ecosystem}/{app_id}/{*subpath}`  | Bearer / Basic License | License-gated package & repository proxy                            |
| `POST`         | `/v1/migrator/import` & `/pull`           | Sesi Vendor            | Impor lisensi legacy (JSON/CSV) atau tarik dari sistem lama         |
| `GET` / `POST` | `/v1/reseller/orgs` & `/{id}/issue`       | Sesi Vendor            | Kelola organisasi reseller & terbitkan seat                         |
| `GET` / `POST` | `/v1/domains` & `/{id}/verify`            | Sesi Vendor            | Daftarkan custom domain & verifikasi DNS TXT                        |
| `GET`          | `/v1/audit-logs` & `/verify`              | Sesi Vendor            | Log audit immutable & verifikasi hash-chain                         |
| `GET` / `POST` | `/v1/enterprise/saml/*` & `/scim/tokens`  | Sesi Vendor / SCIM     | Metadata SP SAML 2.0 & manajemen token SCIM                         |

---

## Contoh Request Utama

### 1. Terbitkan Lisensi dari Backend (S2S)

```bash
curl -X POST https://api.tertaut.id/v1/licenses/issue \
  -H "Authorization: Bearer $TERTAUT_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "appId": "app_studio_pro",
    "customerEmail": "pembeli@mail.com",
    "licenseType": "node_locked",
    "maxSeats": 2
  }'
```

### 2. Aktivasi Klien & Ambil Signed Lease Ed25519

```bash
curl -X POST https://api.tertaut.id/v1/licenses/activate \
  -H "Content-Type: application/json" \
  -d '{
    "licenseKey": "TT-A1B2-C3D4-E5F6",
    "hwidHash": "hwid_9f8e7d6c5b4a",
    "deviceName": "Workstation-01",
    "format": "json"
  }'
```

### 3. Cek Pembaruan Aplikasi (Releases & Updater)

```bash
curl "https://api.tertaut.id/v1/releases/app_studio_pro/check?platform=windows&currentVersion=1.0.0&licenseKey=TT-A1B2-C3D4-E5F6"
```
