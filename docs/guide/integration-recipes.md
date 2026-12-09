# Resep & Contoh Integrasi per Platform 🛠️

Panduan praktis untuk mengintegrasikan **tertaut.com** v3 ke dalam **SaaS Web (Next.js / Node.js)** dan **Aplikasi Desktop (Tauri / Electron / Rust)**.

---

## 1. Web SaaS (Next.js App Router)

Alur checkout & webhook pada Tertaut v3 menggunakan `/v1/checkout/session` dan `/v1/webhooks/{provider}/{app_id}`.

### A. Inisiasi Checkout dari Backend (Server Action)

```ts
// app/actions/billing.ts
"use server";

import { redirect } from "next/navigation";

export async function createCheckoutSession(formData: FormData) {
  const customerEmail = String(formData.get("email") || "");
  const priceId = String(formData.get("priceId") || "");

  const res = await fetch("https://api.tertaut.com/v1/checkout/session", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      appId: process.env.NEXT_PUBLIC_TERTAUT_APP_ID,
      customerEmail,
      priceId,
      currency: "IDR",
      quantity: 1,
    }),
  });

  const data = await res.json();
  if (data.checkoutUrl) {
    redirect(data.checkoutUrl);
  }
}
```

### B. Verifikasi Outbound Webhook (HMAC-SHA256)

```ts
// app/api/webhooks/tertaut/route.ts
import { NextRequest, NextResponse } from "next/server";
import { Tertaut } from "@tertaut/sdk";

export async function POST(req: NextRequest) {
  const rawBody = await req.text();
  const signature = req.headers.get("x-tertaut-signature") || "";
  const secret = process.env.TERTAUT_WEBHOOK_SECRET || "";

  const isValid = await Tertaut.verifyWebhookSignature(rawBody, signature, secret);
  if (!isValid) {
    return NextResponse.json({ error: "Invalid webhook signature" }, { status: 401 });
  }

  const payload = JSON.parse(rawBody);
  console.log("Tertaut event:", payload.event, payload.data);
  return NextResponse.json({ received: true });
}
```

---

## 2. Aplikasi Desktop (TypeScript / Electron / Tauri)

```ts
import { Tertaut, verifyEd25519LeaseOffline } from "@tertaut/sdk";

const tertaut = new Tertaut({
  apiKey: "tt_live_xxxx",
  appId: "app_xxx",
  baseUrl: "https://api.tertaut.com",
});

// 1. Aktivasi online -> memperoleh signedLease & publicKeyB64
const { signedLease, publicKeyB64 } = await tertaut.licensing.activate({
  licenseKey: "TT-XXXX-XXXX-XXXX",
  hwid: deviceHwidHash,
  deviceName: "Workstation",
});

// 2. Verifikasi offline (< 1 ms via WebCrypto Ed25519)
const check = await verifyEd25519LeaseOffline(signedLease, {
  publicKeyB64,
  currentHwid: deviceHwidHash,
});
if (!check.valid) throw new Error(check.reason);
```

---

## 3. Floating License & Air-Gapped Exchange

```ts
// Perpanjang floating seat
const hb = await tertaut.licensing.heartbeat({
  licenseKey: "TT-XXXX-XXXX-XXXX",
  hwid: deviceHwidHash,
});

// Lepaskan floating seat saat aplikasi ditutup
await tertaut.licensing.deactivate({
  licenseKey: "TT-XXXX-XXXX-XXXX",
  hwid: deviceHwidHash,
  leaseKey: hb.leaseKey,
});

// Tukar token air-gap (TAUT-REQ -> TAUT-RES format JSON)
const { responseToken } = await tertaut.licensing.airgapExchange(challengeToken, "json");
```
