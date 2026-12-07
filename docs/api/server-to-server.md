# Server-to-Server & Control Plane API (v3.0)

Dokumentasi endpoint REST **Tertaut v3.0** (`crates/tertaut-server`) untuk otomasi backend server-to-server, aktivasi klien, floating seat, air-gap, metering, dan webhook Dual-Track MoR.

## Autentikasi

- **Server-to-Server API Key (`POST /v1/licenses/issue`):**
  ```http
  Authorization: Bearer <TERTAUT_API_KEY>
  ```
- **Dashboard / Control Plane Session:** Cookie sesi `better-auth` (`/api/auth/*`).
- **Data Plane Klien (Aktivasi, Floating, Air-Gap, Metering):** Endpoint publik dengan validasi kunci lisensi & tanda tangan kriptografis **Ed25519**.
- **Webhook Billing:** Verifikasi tanda tangan HMAC-SHA256 pada header `x-tertaut-signature` / `x-webhook-signature`.

---

## Daftar Endpoint

| Method         | Endpoint                                 | Autentikasi                | Fungsi                                                                             |
| :------------- | :--------------------------------------- | :------------------------- | :--------------------------------------------------------------------------------- |
| `GET`          | `/health`                                | Publik                     | Status kesehatan server & database                                                 |
| `GET` / `POST` | `/v1/products`                           | Sesi Vendor                | Daftar & buat produk baru                                                          |
| `GET`          | `/v1/products/{app_id}/public-key`       | Publik                     | Ambil Ed25519 Public Key produk (Base64)                                           |
| `GET` / `POST` | `/v1/licenses`                           | Sesi Vendor                | Daftar & terbitkan lisensi dari dashboard                                          |
| `POST`         | `/v1/licenses/issue`                     | Sesi / `TERTAUT_API_KEY`   | Terbitkan lisensi secara terprogram (S2S)                                          |
| `POST`         | `/v1/licenses/{license_id}/revoke`       | Sesi Vendor                | Cabut lisensi (`REVOKED`)                                                          |
| `POST`         | `/v1/licenses/activate`                  | Publik (Klien)             | Aktivasi perangkat (HWID/domain) & terbitkan Signed Lease                          |
| `POST`         | `/v1/licenses/floating/heartbeat`        | Publik (Klien)             | Perbarui heartbeat concurrent floating seat                                        |
| `POST`         | `/v1/licenses/floating/release`          | Publik (Klien)             | Lepaskan floating seat                                                             |
| `POST`         | `/v1/licenses/airgap/exchange`           | Publik (Klien)             | Tukar challenge `TAUT-REQ` menjadi `TAUT-RES`                                      |
| `POST`         | `/v1/metering/sync`                      | Publik (Klien)             | Sinkronisasi batch metrik pemakaian lokal                                          |
| `GET`          | `/v1/metering/summary`                   | Sesi Vendor                | Ringkasan agregat pemakaian per produk                                             |
| `POST`         | `/v1/webhooks/{provider}/{app_id}`       | HMAC Webhook               | Terima webhook `mayar`, `xendit`, `midtrans`, `stripe`, `polar`, `paddle`, `creem` |
| `GET` / `POST` | `/v1/billing-connectors`                 | Sesi Vendor                | Kelola secret webhook & track konektor billing                                     |
| `GET` / `POST` | `/v1/account/plan`                       | Sesi Vendor                | Cek & ubah paket langganan (`free`, `indie_pro`, `scale`, `enterprise`)            |
| `GET`          | `/v1/account/ledger`                     | Sesi Vendor                | Histori settlement ledger transaksi webhook                                        |
| `GET` / `POST` | `/v1/proxy-upstreams`                    | Sesi Vendor                | Konfigurasi upstream `npm`, `composer`, `cargo`, `docker`, `github`                |
| `GET`          | `/proxy/{ecosystem}/{app_id}/{*subpath}` | Bearer / Basic License Key | License-gated package & repository proxy                                           |
| `POST`         | `/v1/migrator/import`                    | Sesi Vendor                | Impor lisensi legacy tanpa ganti kunci                                             |
| `GET` / `POST` | `/v1/reseller/orgs`                      | Sesi Vendor                | Kelola organisasi reseller multi-tier                                              |
| `GET` / `POST` | `/v1/domains` & `/verify`                | Sesi Vendor                | Daftarkan custom domain & verifikasi DNS TXT                                       |
| `GET`          | `/v1/audit-logs`                         | Sesi Vendor                | Log audit immutable                                                                |

---

## Contoh: Terbitkan Lisensi dari Backend (S2S)

```bash
curl -X POST https://api.tertaut.id/v1/licenses/issue \
  -H "Authorization: Bearer $TERTAUT_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "app_id": "app_studio_pro",
    "customer_email": "pembeli@mail.com",
    "model": "node_locked",
    "max_devices": 2
  }'
```

## Contoh: Aktivasi Klien & Ambil Signed Lease Ed25519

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
