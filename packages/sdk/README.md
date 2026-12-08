# @tertaut/sdk

SDK ringan (**zero dependency**, berbasis Web Crypto) untuk [tertaut.com](https://tertaut.com) v3: checkout Merchant-of-Record (MoR) dan lisensi universal dengan **Ed25519 Signed Lease** (`verifyEd25519LeaseOffline`).

Berjalan di Browser, Desktop (Tauri/Electron), Node.js, Bun, dan React Native.

## Instalasi

```bash
npm install @tertaut/sdk
# bun add @tertaut/sdk
# pnpm add @tertaut/sdk
```

## Mulai Cepat

```ts
import { Tertaut, verifyEd25519LeaseOffline } from "@tertaut/sdk";

const tertaut = new Tertaut({
  apiKey: "tt_live_xxxx", // tt_live_... = produksi, tt_test_... = sandbox
  baseUrl: "https://tertaut.com", // ganti ke http://localhost:3000 saat dev lokal
  appId: "app_xxx",
});
```

### Aktivasi & Verifikasi Offline (Ed25519 Signed Lease)

```ts
const { signedLease, publicKeyB64 } = await tertaut.licensing.activate({
  licenseKey: "TT-XXXX-XXXX-XXXX",
  hwid: "device_hwid_hash",
  deviceName: "MacBook Pro",
});

// Verifikasi lokal tanpa memanggil server (< 1 ms, Web Crypto Ed25519)
const result = await verifyEd25519LeaseOffline(signedLease, {
  publicKeyB64,
  currentHwid: "device_hwid_hash",
});

if (result.valid) {
  console.log("Aktif:", result.payload?.features);
}
```

### Floating License (Heartbeat & Release)

```ts
const hb = await tertaut.licensing.heartbeat({
  licenseKey: "TT-XXXX-XXXX-XXXX",
  hwid: "device_hwid_hash",
});

await tertaut.licensing.deactivate({
  licenseKey: "TT-XXXX-XXXX-XXXX",
  hwid: "device_hwid_hash",
  leaseKey: hb.leaseKey,
});
```

### Checkout & Validasi Kupon

```ts
const coupon = await tertaut.validateCoupon({
  couponCode: "PROMO2026",
  priceId: "prc_xxx",
} as any);

const { checkoutUrl } = await tertaut.checkout({
  customerEmail: "pembeli@example.com",
  priceId: "prc_xxx",
  couponCode: "PROMO2026",
  autoRedirect: true,
} as any);
```

### Verifikasi Webhook (HMAC-SHA256)

```ts
const isValid = await Tertaut.verifyWebhookSignature(
  rawBodyString,
  headers["x-tertaut-signature"],
  webhookSecret
);
```

## Lisensi

UNLICENSED — © tertaut.com. All rights reserved.
