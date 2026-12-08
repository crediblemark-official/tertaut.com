# Panduan Mulai Cepat (Getting Started)

Panduan integrasi end-to-end untuk **Tertaut v3.0** (`crates/tertaut-server`), mulai dari membuat workspace produk hingga memverifikasi lisensi secara offline dan mendistribusikan update.

---

## 0. Base URL & Mode Sandbox

| Lingkungan | Base URL (default)          | Keterangan                                                           |
| ---------- | --------------------------- | -------------------------------------------------------------------- |
| Lokal      | `http://localhost:3000`     | Server `tertaut-server` lokal + VitePress/Astro static bundle        |
| Produksi   | `https://tertaut.com`       | Endpoint utama produksi atau custom domain yang Anda verifikasi      |
| Sandbox    | `TERTAUT_SANDBOX_MODE=true` | Mengaktifkan tombol **Simulasi Pembelian** & `/v1/checkout/complete` |

> Pada UI Dashboard (**Ringkasan → Quickstart & Integrasi SDK**), seluruh cuplikan kode dan template `.env` otomatis terisi oleh `window.location.origin` yang sedang Anda buka.

---

## 1. Buat Workspace Produk

1. Masuk ke `/login/` lalu buka **Dashboard → Produk → + Produk Baru**.
2. Isi nama produk, slug opsional, harga default, mata uang (`IDR` / `USD`), dan tipe aplikasi (`desktop_onprem`, `floating_seat`, `ai_metered`, `proxy_only`).
3. Setelah tersimpan, Anda langsung masuk ke **Workspace Produk**.

---

## 2. Ambil 3 Kredensial Developer (Tab Ringkasan)

Di dalam Workspace Produk → tab **Ringkasan**, kartu **Kredensial Developer** menyatukan tiga kredensial utama:

| Kredensial             | Variabel Env         | Sifat & Lokasi Penggunaan                                                              |
| :--------------------- | :------------------- | :------------------------------------------------------------------------------------- |
| **App ID**             | `TERTAUT_APP_ID`     | **Publik.** Dipakai di aplikasi client dan URL Hosted Checkout (`/pay/?app={app_id}`). |
| **Ed25519 Public Key** | `TERTAUT_PUBLIC_KEY` | **Publik.** Ditanam di binary client untuk verifikasi offline lease `<1 ms`.           |
| **S2S Secret API Key** | `TERTAUT_API_KEY`    | **RAHASIA (`tt_live_...`).** Hanya untuk backend server / script CLI S2S.              |

- Klik **Salin `.env`** untuk menyalin keempat variabel sekaligus (`TERTAUT_BASE_URL`, `TERTAUT_APP_ID`, `TERTAUT_PUBLIC_KEY`, `TERTAUT_API_KEY`).
- Jika `S2S Secret API Key` hilang atau perlu diganti, klik **Regenerate API Key** pada kartu yang sama (`POST /v1/products/{app_id}/rotate-api-key`). Key penuh yang baru tampil satu kali dan langsung menonaktifkan key lama.

> **PERINGATAN KEAMANAN:** Jangan pernah menanam `TERTAUT_API_KEY` (`tt_live_...`) di frontend browser, binary desktop, atau repositori publik. Aplikasi client cukup menggunakan `App ID` dan `Ed25519 Public Key`.

---

## 3. Atur Harga, Kupon & Hosted Checkout

1. Buka tab **Harga & Kupon** untuk menambahkan paket berjenjang (**Multi-Plan Pricing**, mis. `Personal 1 Device`, `Studio 5 Seats`) beserta kode kupon diskon (`PERCENT` atau `FIXED`).
2. Arahkan pembeli ke halaman kasir resmi Tertaut:
   `https://<domain-anda>/pay/?app=<APP_ID>`
3. Untuk konektor pembayaran langsung (Mayar.id, Xendit, Midtrans, Stripe, Polar, Paddle, Creem), konfigurasi secret pada tab **Distribusi & Webhook → Payment Webhook** dan arahkan webhook provider ke `/v1/webhooks/{provider}/{app_id}`. Pembuatan sesi checkout langsung dari server tersedia untuk `xendit`, `mayar`, dan `stripe`; provider MoR (`polar`, `paddle`, `creem`) menggunakan checkout bawaan masing-masing dan sinkron via webhook.
4. Di mode sandbox, uji penerbitan lisensi + settlement ledger dalam satu klik lewat tombol **Simulasi Pembelian** di tab **Ringkasan**.

---

## 4. Aktivasi Online & Verifikasi Offline (`<1 ms`)

### A. Sisi Client (Desktop / CLI / Plugin)

Kirim `licenseKey` dan `hwidHash` perangkat ke `POST /v1/licenses/activate` untuk memperoleh `signedLease` bertanda tangan Ed25519:

```bash
curl -X POST https://api.tertaut.com/v1/licenses/activate \
  -H "Content-Type: application/json" \
  -d '{
    "licenseKey": "TT-XXXX-XXXX-XXXX",
    "hwidHash": "blake3_device_fingerprint",
    "deviceName": "Workstation-01",
    "format": "json"
  }'
```

Lalu verifikasi `signedLease` di perangkat pengguna tanpa internet dengan `@tertaut/sdk` (atau `tertaut-sdk` di Rust / Python / JVM / Go / C# / Swift):

```ts
import { verifyEd25519LeaseOffline } from "@tertaut/sdk";

const check = await verifyEd25519LeaseOffline(res.signedLease, {
  publicKeyB64: process.env.TERTAUT_PUBLIC_KEY!,
  currentHwid: deviceFingerprint,
});
if (!check.valid) throw new Error(check.reason);
```

### B. Sisi Backend Server-to-Server (Penerbitan Programatik)

Gunakan `TERTAUT_API_KEY` dari backend Anda jika ingin menerbitkan lisensi setelah proses order kustom selesai:

```bash
curl -X POST https://api.tertaut.com/v1/licenses/issue \
  -H "Authorization: Bearer $TERTAUT_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "appId": "app_studio_pro",
    "customerEmail": "pembeli@perusahaan.id",
    "licenseType": "node_locked",
    "maxSeats": 2
  }'
```

---

## 5. Rilis & Auto-Updater Terlindungi Lisensi (Opsional)

1. Buka Workspace Produk → **Distribusi & Webhook → Releases & Updater**.
2. Daftarkan versi terbaru (`version`, `platform`, `artifactUrl`, `sha256`, `notes`, dan centang `requiresActiveMaintenance` bila perlu).
3. Aplikasi client cukup memanggil:

```http
GET /v1/releases/{app_id}/check?platform=windows&currentVersion=1.0.0&licenseKey=TT-XXXX-XXXX-XXXX
```

Server akan memeriksa SemVer dan memastikan status lisensi `ACTIVE` serta masa maintenance belum habis sebelum mengembalikan URL unduhan update.
