# Hosted Checkout & Sandbox Simulator

Tertaut v3.0 menyediakan antarmuka kasir bawaan (**Hosted Checkout**) di `/pay/?app={app_id}` serta **Sandbox Simulator** untuk menguji alur pembelian, multi-plan pricing, kupon diskon, settlement ledger, hingga penerbitan kunci lisensi Ed25519 tanpa memproses transaksi uang sungguhan.

---

## 1. Mengakses Hosted Checkout

Setiap produk yang Anda buat di Dashboard otomatis memiliki tautan kasir publik:

- **URL Checkout:** `/pay/?app=<APP_ID>`
- **Pre-select Paket / Kupon (opsional):** Anda dapat mengirim query `?app=<APP_ID>&priceId=<PRICE_ID>&coupon=<CODE>` atau membiarkan pembeli memilih paket harga langsung di halaman checkout.

Endpoint publik pendukung halaman kasir:

- `GET /v1/checkout/product/{app_id}` — Mengambil detail produk, mata uang, harga default, dan daftar paket harga aktif (`product_prices`).
- `POST /v1/checkout/validate-coupon` — Menghitung potongan harga kupon (`PERCENT` / `FIXED`) secara server-side agar nominal tidak bisa dimanipulasi di client.
- `POST /v1/checkout/session` — Membuka sesi checkout pembayaran.

---

## 2. Pengujian Mode Sandbox (`TERTAUT_SANDBOX_MODE=true`)

Ketika server dijalankan dengan `TERTAUT_SANDBOX_MODE=true`:

### A. Simulasi Satu Klik dari Dashboard

1. Buka **Dashboard → Workspace Produk → Ringkasan**.
2. Pada banner biru **SANDBOX · Simulator Pembelian Lokal**, klik **Simulasi Pembelian**.
3. Server langsung memanggil `POST /v1/checkout/complete`, menerbitkan kunci lisensi aktif, mencatat baris di **Settlement Ledger**, dan memicu **Outbound Webhook** (jika dikonfigurasi).

### B. Simulasi via REST API

```bash
curl -X POST http://localhost:3000/v1/checkout/complete \
  -H "Content-Type: application/json" \
  -d '{
    "appId": "app_studio_pro",
    "customerEmail": "pembeli.uji@contoh.id",
    "paymentMethod": "qris"
  }'
```

### C. Setelah Simulasi Berhasil

- Lisensi baru berstatus `ACTIVE` langsung muncul di tab **Lisensi → Kunci & Perangkat** dan menu global **Pesanan**.
- Anda dapat langsung menyalin `licenseKey` tersebut dan mengujinya di aplikasi client (`/v1/licenses/activate`), di `/tools/` (**Dev Tools**), maupun di `/portal/` (**Customer Portal**).
