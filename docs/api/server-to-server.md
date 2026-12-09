# Autentikasi & Pola Server-to-Server (S2S)

> **Daftar Endpoint Lengkap & Try It Out:** Buka **[API Reference (RapiDoc)](/docs/api-reference/)** atau unduh spesifikasi **[`openapi.json`](/openapi.json)**.

Halaman ini merangkum pola autentikasi, keamanan webhook, dan format respons API **Tertaut v3.0** (`crates/tertaut-server`).

---

## 1. Skema Autentikasi

| Jenis Endpoint                                                                                                 | Header / Mekanisme                                                          | Contoh                                              |
| :------------------------------------------------------------------------------------------------------------- | :-------------------------------------------------------------------------- | :-------------------------------------------------- |
| **Server-to-Server (S2S)** (`/verify`, `/sync`, `/entitlements`, `/licenses/issue`, `overrideAmountCents`)     | Header `x-tertaut-api-key` atau `Authorization: Bearer`                     | `x-tertaut-api-key: tt_live_...`                    |
| **Data Plane Klien** (`/licenses/activate`, `/floating/*`, `/airgap/*`, `/releases/*/check`, `/metering/sync`) | Publik — divalidasi lewat `appId`, `licenseKey`, & tanda tangan **Ed25519** | Body JSON `{ "appId": "...", "licenseKey": "..." }` |
| **Control Plane Dashboard**                                                                                    | Cookie sesi `better-auth` (`/api/auth/*`)                                   | Otomatis di browser Dashboard                       |
| **Inbound Billing Webhook** (`/v1/webhooks/{provider}/{app_id}`)                                               | Signature / HMAC provider                                                   | Diverifikasi per provider                           |

> **Mode Test vs Live:** Key berawalan `tt_test_...` otomatis berjalan di track test; key berawalan `tt_live_...` berjalan di track produksi.

---

## 2. Verifikasi Outbound Webhook (HMAC-SHA256)

Saat event seperti `license.issued`, `license.activated`, `license.revoked`, atau `checkout.completed` terjadi, Tertaut mengirim request `POST` ke URL webhook Anda dengan header:

- `X-Tertaut-Signature`: signature hex **HMAC-SHA256** dari raw request body menggunakan webhook secret produk Anda.
- `X-Tertaut-Event`: nama event yang memicu pengiriman.

Contoh verifikasi di Node.js / Bun:

```ts
import crypto from "node:crypto";

export function verifyTertautWebhook(
  rawBody: string,
  signatureHex: string,
  secret: string
): boolean {
  const expected = crypto.createHmac("sha256", secret).update(rawBody).digest("hex");
  return crypto.timingSafeEqual(Buffer.from(expected), Buffer.from(signatureHex));
}
```

---

## 3. Format Error Standar

Seluruh error API mengembalikan status HTTP `4xx`/`5xx` dengan payload JSON:

```json
{
  "error": "Pesan error deskriptif"
}
```

Untuk mencoba setiap endpoint secara langsung di browser, gunakan **[API Reference (RapiDoc)](/docs/api-reference/)**.
