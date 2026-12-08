# Environment & Keamanan Kredensial

Panduan penyimpanan variabel environment pada aplikasi **klien** dan **backend server-to-server (S2S)** untuk **Tertaut v3.0**.

---

## Ringkasan 4 Variabel Utama

Seluruh nilai ini tersedia di satu tempat pada **Dashboard → Workspace Produk → Ringkasan → Kredensial Developer** (klik **Salin `.env`**):

| Variabel             | Contoh Value              | Sifat       | Kegunaan                                                               |
| :------------------- | :------------------------ | :---------- | :--------------------------------------------------------------------- |
| `TERTAUT_BASE_URL`   | `https://api.tertaut.com` | **Publik**  | Base URL server Tertaut (lokal: `http://localhost:3000`)               |
| `TERTAUT_APP_ID`     | `app_studio_pro`          | **Publik**  | ID produk untuk checkout & manajemen lisensi                           |
| `TERTAUT_PUBLIC_KEY` | `MCowBQYDK2VwAyEA...`     | **Publik**  | Ed25519 Public Key (Base64) untuk verifikasi offline `<1 ms` di client |
| `TERTAUT_API_KEY`    | `tt_live_9f8a7b6c5d4e...` | **RAHASIA** | Bearer token khusus backend untuk `POST /v1/licenses/issue` & otomasi  |

---

## 1. Aplikasi Client (Desktop Tauri/Electron, CLI, Plugin, Web Publik)

Aplikasi client **tidak membutuhkan** `TERTAUT_API_KEY`. Cukup tanamkan `BASE_URL`, `APP_ID`, dan `PUBLIC_KEY` untuk mengaktifkan kunci lisensi dan memverifikasi tanda tangan Ed25519 secara lokal:

### Vite / Tauri / Electron

```sh
# .env (aman dibundle ke sisi client)
VITE_TERTAUT_BASE_URL=https://api.tertaut.com
VITE_TERTAUT_APP_ID=app_studio_pro
VITE_TERTAUT_PUBLIC_KEY=MCowBQYDK2VwAyEA...
```

### Next.js

```sh
# .env.local (hanya variabel publik yang memakai NEXT_PUBLIC_)
NEXT_PUBLIC_TERTAUT_BASE_URL=https://api.tertaut.com
NEXT_PUBLIC_TERTAUT_APP_ID=app_studio_pro
NEXT_PUBLIC_TERTAUT_PUBLIC_KEY=MCowBQYDK2VwAyEA...
```

---

## 2. Backend Server-to-Server (Node / Bun / Rust / Go / Python)

Jika backend Anda menerbitkan lisensi secara terprogram (`POST /v1/licenses/issue`) di luar Hosted Checkout / Payment Webhook, simpan keempat variabel di `.env` server **tanpa** prefiks `VITE_` atau `NEXT_PUBLIC_`:

```sh
TERTAUT_BASE_URL=https://api.tertaut.com
TERTAUT_APP_ID=app_studio_pro
TERTAUT_PUBLIC_KEY=MCowBQYDK2VwAyEA...
TERTAUT_API_KEY=tt_live_9f8a7b6c5d4e...
```

```ts
const resp = await fetch(`${process.env.TERTAUT_BASE_URL}/v1/licenses/issue`, {
  method: "POST",
  headers: {
    Authorization: `Bearer ${process.env.TERTAUT_API_KEY}`,
    "Content-Type": "application/json",
  },
  body: JSON.stringify({
    appId: process.env.TERTAUT_APP_ID,
    customerEmail: "pembeli@perusahaan.id",
    licenseType: "node_locked",
    maxSeats: 2,
  }),
});
```

---

## 3. Rotasi Key Jika Terjadi Kebocoran

1. **S2S API Key bocor (`TERTAUT_API_KEY`):**
   - Buka **Dashboard → Workspace Produk → Ringkasan → Kredensial Developer**.
   - Klik **Regenerate API Key** lalu **Konfirmasi Regenerate** (`POST /v1/products/{app_id}/rotate-api-key`).
   - Key lama langsung tidak berlaku dan key baru tampil sekali untuk disimpan ke `.env` backend Anda.
2. **Ed25519 Signing Key perlu dirotasi:**
   - Buka **Dashboard → Workspace Produk → Lisensi → Air-Gap & Signing Key** untuk melakukan rotasi pasangan kunci penandatanganan Ed25519 (`POST /v1/products/{app_id}/rotate-key`).
   - Perbarui nilai `TERTAUT_PUBLIC_KEY` pada rilis aplikasi berikutnya.
