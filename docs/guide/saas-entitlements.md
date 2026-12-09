# SaaS & Entitlements

Untuk aplikasi web/SaaS, Anda tidak perlu mengisi form paket harga atau tipe lisensi satu per satu di UI. Cukup definisikan paket dan entitlement melalui API `/sync`, lalu cek hak akses user dari backend Anda.

---

## 1. Auto-Konfigurasi Paket & Entitlement (`/sync`)

Endpoint `POST /v1/products/{app_id}/sync` bersifat **idempoten** — aman dipanggil berulang kali saat deploy atau dari script setup.

```bash
curl -X POST "$TERTAUT_BASE_URL/v1/products/$TERTAUT_APP_ID/sync" \
  -H "x-tertaut-api-key: $TERTAUT_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "entitlements": [
      { "key": "pro_access", "name": "Pro Access" }
    ],
    "prices": [
      {
        "name": "Pro Monthly",
        "pricingModel": "SUBSCRIPTION",
        "billingInterval": "MONTHLY",
        "amountIdr": 99000,
        "amountUsdCents": 900,
        "entitlementKeys": ["pro_access"],
        "autoIssueLicense": false
      }
    ]
  }'
```

Setelah `/sync` berhasil, Tertaut otomatis membuat entitlement, paket harga (`product_prices`), dan mapping offering sehingga pembeli yang selesai checkout langsung memperoleh entitlement `pro_access`.

---

## 2. Cek Hak Akses Pelanggan di Backend

Saat user login atau mengakses fitur berbayar di SaaS Anda, panggil dari backend:

```http
GET /v1/customers/{email_or_id}/entitlements
x-tertaut-api-key: $TERTAUT_API_KEY
```

Contoh implementasi TypeScript / Node / Bun:

```ts
export async function hasProAccess(email: string): Promise<boolean> {
  const res = await fetch(
    `${process.env.TERTAUT_BASE_URL}/v1/customers/${encodeURIComponent(email)}/entitlements`,
    {
      headers: { "x-tertaut-api-key": process.env.TERTAUT_API_KEY! },
      cache: "no-store",
    }
  );
  if (!res.ok) return false;
  const data = await res.json();
  return (
    Array.isArray(data.entitlements) &&
    data.entitlements.some(
      (e: { key: string; status: string }) => e.key === "pro_access" && e.status === "ACTIVE"
    )
  );
}
```

---

## 3. Harga Dinamis (Backend-Only)

Jika aplikasi Anda menghitung harga secara dinamis (misalnya berdasarkan jumlah seat kustom, pemakaian, atau penawaran enterprise), kirim `overrideAmountCents` saat membuat sesi checkout dari backend dengan header `x-tertaut-api-key`:

```ts
const res = await fetch(`${process.env.TERTAUT_BASE_URL}/v1/checkout/session`, {
  method: "POST",
  headers: {
    "x-tertaut-api-key": process.env.TERTAUT_API_KEY!,
    "Content-Type": "application/json",
  },
  body: JSON.stringify({
    appId: process.env.TERTAUT_APP_ID,
    customerEmail: "klien@perusahaan.id",
    overrideAmountCents: 250000, // dalam satuan terkecil mata uang (mis. Rp 250.000)
    description: "Custom Team Plan (5 Seats)",
    testMode: process.env.NODE_ENV !== "production",
  }),
});
const { checkoutUrl } = await res.json();
```

> **Keamanan:** Jika `overrideAmountCents` dikirim dari browser tanpa `x-tertaut-api-key` yang valid, server akan menolak permintaan tersebut agar harga tidak bisa dimanipulasi dari sisi klien.
