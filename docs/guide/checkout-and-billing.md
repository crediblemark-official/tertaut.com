# Checkout, Kupon & Mode Test/Live

Tertaut menyediakan halaman kasir siap pakai (**Hosted Checkout**) di `/pay/?app={app_id}` lengkap dengan dukungan kupon, multi-plan pricing, simulasi sandbox, dan konektor pembayaran lokal maupun global.

---

## 1. Mode `TEST` vs `LIVE`

Di sidebar Dashboard terdapat switcher **`LIVE` / `TEST`**:

| Aspek                        | Mode `TEST`                                       | Mode `LIVE`                         |
| :--------------------------- | :------------------------------------------------ | :---------------------------------- |
| **API Key**                  | `tt_test_...`                                     | `tt_live_...`                       |
| **URL Checkout**             | `/pay/?app={app_id}&test=1`                       | `/pay/?app={app_id}`                |
| **Data Lisensi & Transaksi** | Terpisah di environment test (`TT-TEST-...`)      | Data produksi nyata (`TT-LIVE-...`) |
| **Simulasi Pembayaran**      | Aktif (dapat diselesaikan 1 klik tanpa uang riil) | Menggunakan gateway / MoR aktif     |

---

## 2. Alur Hosted Checkout (`/pay/`)

1. Arahkan pembeli ke:
   ```text
   https://tertaut.com/pay/?app=<TERTAUT_APP_ID>
   ```
   Untuk pengujian mode test, tambahkan `&test=1`.
2. Halaman `/pay/` otomatis memuat paket harga dari `GET /v1/checkout/product/{app_id}` dan mendukung validasi kode diskon lewat `POST /v1/checkout/validate-coupon`.
3. Untuk alur kustom atau harga dinamis, backend Anda dapat membuat sesi terlebih dahulu melalui `POST /v1/checkout/session` lalu me-redirect pembeli ke `checkoutUrl`.

---

## 3. Simulasi Sandbox (Dashboard & API)

- **Via Dashboard UI:** Buka **Licensing & Security → tombol `Simulasi`** untuk mengetes penerbitan lisensi + pencatatan transaksi secara instan.
- **Via API:** Panggil `POST /v1/checkout/complete` dengan `{ "appId": "...", "customerEmail": "pembeli@mail.com", "priceId": "prc_...", "testMode": true }` saat `TERTAUT_SANDBOX_MODE=true` atau `testMode: true`.

---

## 4. Payment Connector & Merchant of Record (MoR)

Tertaut mendukung integrasi webhook pembayaran ke `/v1/webhooks/{provider}/{app_id}`:

- **Gateway Lokal:** `mayar`, `xendit`, `midtrans` (pembuatan sesi langsung mendukung `xendit`, `mayar`, `stripe`).
- **MoR Global:** `stripe`, `polar`, `paddle`, `creem`.

Konfigurasikan secret konektor di **Dashboard → Monetization & Billing / Settings**, lalu arahkan webhook dari dashboard provider ke endpoint Tertaut. Saat pembayaran sukses atau refund terjadi, Tertaut otomatis menerbitkan atau mencabut lisensi serta memperbarui entitlement pelanggan.
