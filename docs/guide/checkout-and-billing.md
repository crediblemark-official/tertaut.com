# Checkout, Kupon & Mode Test/Live

Tertaut menyediakan halaman kasir siap pakai (**Hosted Checkout**) di `/pay/?app={app_id}` lengkap dengan dukungan kupon, multi-plan pricing, simulasi sandbox, dan Managed Payment.

---

## 1. Mode `TEST` vs `LIVE`

Di sidebar Dashboard terdapat switcher **`LIVE` / `TEST`**:

| Aspek                        | Mode `TEST`                                       | Mode `LIVE`                         |
| :--------------------------- | :------------------------------------------------ | :---------------------------------- |
| **API Key**                  | `tt_test_...`                                     | `tt_live_...`                       |
| **URL Checkout**             | `/pay/?app={app_id}&test=1`                       | `/pay/?app={app_id}`                |
| **Data Lisensi & Transaksi** | Terpisah di environment test (`TT-TEST-...`)      | Data produksi nyata (`TT-LIVE-...`) |
| **Simulasi Pembayaran**      | Aktif (dapat diselesaikan 1 klik tanpa uang riil) | Menggunakan Managed Payment aktif   |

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

## 4. Managed Payment API

Gunakan API ini dari backend Anda untuk membuat payment link tanpa membuka dashboard. Kelola API Key dari **Dashboard → Payment → API & Pengaturan → API Key**. Dashboard hanya menampilkan preview untuk key yang sudah tersimpan; saat memutar key, salin key baru yang ditampilkan karena nilai penuh tidak ditampilkan lagi setelah panel ditutup atau dimuat ulang. Simpan key sebagai secret di backend; jangan pernah menaruhnya di frontend.

Kirim `POST /v1/payments` dengan header `x-api-key`. Untuk key Sandbox gunakan key berawalan `mp_test_`; key Live berawalan `mp_live_`.

```bash
curl -X POST "$TERTAUT_BASE_URL/v1/payments" \
  -H "Content-Type: application/json" \
  -H "x-api-key: $TERTAUT_MANAGED_PAYMENT_API_KEY" \
  -d '{
    "order_id": "ORD-2026-001",
    "amount": 50000,
    "currency": "IDR",
    "expires_in_hours": 24,
    "success_return_url": "https://app.example.com/payment/success",
    "cancel_return_url": "https://app.example.com/payment/cancel",
    "payment_method_type_code": "qris"
  }'
```

Nominal `amount`, `fee`, dan `net_amount` menggunakan satuan terkecil mata uang (contoh: rupiah untuk IDR). Respons memuat `payment_link_url` untuk dibagikan kepada pembeli:

```json
{
  "payment_id": "mpay_...",
  "order_id": "ORD-2026-001",
  "amount": 50000,
  "fee": 2500,
  "net_amount": 47500,
  "currency": "IDR",
  "payment_link_url": "https://tertaut.com/pay-link/?id=mpay_...",
  "status": "pending",
  "mode": "sandbox",
  "expires_at": "2026-12-13T16:00:00Z"
}
```

Jika Webhook URL dikonfigurasi, Tertaut mengirim event pembayaran dengan signature HMAC-SHA256 pada header `X-Tertaut-Signature`. Verifikasi signature menggunakan raw request body sebelum memproses event:

```js
import crypto from "node:crypto";

export function verifyPaymentWebhook(rawBody, signature, secret) {
  const expected = crypto.createHmac("sha256", secret).update(rawBody).digest();
  const received = Buffer.from(signature || "", "hex");
  return received.length === expected.length && crypto.timingSafeEqual(received, expected);
}
```
