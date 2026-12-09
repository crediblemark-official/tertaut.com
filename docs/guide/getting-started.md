# Quickstart & `.env`

Panduan singkat menyiapkan kredensial **Tertaut v3.0** hingga produk terverifikasi siap pakai.

---

## 1. Buat Produk & Pilih Mode (`TEST` / `LIVE`)

1. Masuk ke `/login/` lalu buka **Dashboard → + Produk Baru**.
2. Di sidebar Dashboard, gunakan toggle **`LIVE` / `TEST`** sesuai kebutuhan:
   - **`TEST`**: memakai API Key `tt_test_...` dan checkout simulasi (`?test=1`), tidak menyentuh transaksi produksi.
   - **`LIVE`**: memakai API Key `tt_live_...` untuk produksi.

---

## 2. Siapkan 4 Variabel `.env`

Di **Workspace Produk → Overview**, salin 4 kredensial berikut ke `.env` proyek Anda:

| Variabel             | Contoh Value                  | Sifat       | Kegunaan                                                             |
| :------------------- | :---------------------------- | :---------- | :------------------------------------------------------------------- |
| `TERTAUT_BASE_URL`   | `https://api.tertaut.com`     | **Publik**  | Base URL API Tertaut (`https://api.tertaut.com`)                     |
| `TERTAUT_APP_ID`     | `app_498ae2da6643`            | **Publik**  | ID produk untuk checkout, SDK, & manajemen lisensi                   |
| `TERTAUT_PUBLIC_KEY` | `3YgBGg1PVR5bQJaG...`         | **Publik**  | Ed25519 Public Key (Base64) untuk verifikasi offline `<1 ms`         |
| `TERTAUT_API_KEY`    | `tt_test_...` / `tt_live_...` | **RAHASIA** | S2S Secret Key khusus backend server / CLI (jangan taruh di client!) |

> **Aturan Keamanan Client vs Backend:**
>
> - **Aplikasi Client** (Tauri, Electron, Next.js `NEXT_PUBLIC_`, Vite `VITE_`) cukup memakai `TERTAUT_BASE_URL`, `TERTAUT_APP_ID`, dan `TERTAUT_PUBLIC_KEY`.
> - **Backend Server (S2S)** menyimpan keempat variabel termasuk `TERTAUT_API_KEY`. Jika key bocor, rotasi lewat tombol **Regenerate** di Overview atau `POST /v1/products/{app_id}/rotate-api-key`.

---

## 3. Pasang Cepat dengan AI Prompt (Direkomendasikan)

Tertaut menyediakan **AI Prompt** dinamis di **Overview → Salin Prompt AI & Pasang** yang sudah terisi `APP_ID`, `PUBLIC_KEY`, paket harga aktif, dan entitlement Anda.

1. Klik **Salin Prompt** lalu tempel ke AI coding agent Anda (Cursor, Antigravity, Claude Code, dll.).
2. Agent akan memanggil API `/sync` (bila belum ada paket/entitlement) dan memverifikasi kesiapan via `/verify`.
3. Klik tombol **Verifikasi Setup** di Dashboard untuk memastikan `Public Key`, `Paket Harga`, `Entitlement`, dan `Mapping` sudah aktif.

---

## 4. Uji Koneksi API Pertama

Cek status produk langsung dari terminal dengan `TERTAUT_API_KEY` Anda:

```bash
curl -s https://api.tertaut.com/v1/products/$TERTAUT_APP_ID/verify \
  -H "x-tertaut-api-key: $TERTAUT_API_KEY"
```

Contoh respons saat produk siap:

```json
{
  "verified": true,
  "authMode": "api_key",
  "isTestMode": false,
  "checks": {
    "hasApiKeyAccess": true,
    "hasPublicKey": true,
    "hasActivePrice": true,
    "hasEntitlement": true,
    "hasOfferingMapping": true,
    "readyForCheckout": true
  }
}
```

Lanjutkan sesuai arsitektur aplikasi Anda:

- Untuk **SaaS / Web App**: lanjut ke [SaaS & Entitlements](/docs/guide/saas-entitlements/).
- Untuk **Desktop / CLI / Plugin**: lanjut ke [Licensing & Ed25519](/docs/guide/licensing-ed25519/).
