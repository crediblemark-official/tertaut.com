import { createHmac, createPublicKey, timingSafeEqual, verify } from "node:crypto";

export interface TertautSaasConfig {
  serverUrl: string;
  appId: string;
  apiKey: string;
  webhookSecret: string;
  publicKeyB64?: string;
}

export function getConfig(): TertautSaasConfig {
  return {
    serverUrl: (
      process.env.TERTAUT_SERVER_URL ||
      process.env.TERTAUT_BASE_URL ||
      "http://localhost:3000"
    ).replace(/\/+$/, ""),
    appId: process.env.TERTAUT_PRODUCT_ID || process.env.TERTAUT_APP_ID || "app_demo_saas",
    apiKey: process.env.TERTAUT_API_KEY || "tt_live_replace_me",
    webhookSecret: process.env.TERTAUT_WEBHOOK_SECRET || "whsec_outbound_demo",
    publicKeyB64: process.env.TERTAUT_PUBLIC_KEY_B64 || process.env.TERTAUT_PUBLIC_KEY,
  };
}

/** 1. Verifikasi HMAC-SHA256 Outbound Webhook dari Tertaut */
export function verifyTertautWebhookSignature(
  rawBody: string | Buffer,
  signatureHeader: string | null,
  secret: string
): boolean {
  if (!signatureHeader || !secret) return false;
  const cleanSig = signatureHeader.trim().replace(/^sha256=/i, "");
  const expected = createHmac("sha256", secret).update(rawBody).digest("hex");
  const a = Buffer.from(cleanSig, "hex");
  const b = Buffer.from(expected, "hex");
  return a.length === b.length && a.length > 0 && timingSafeEqual(a, b);
}

/** 2. Verifikasi Ed25519 Offline Lease (untuk self-hosted / air-gapped node) */
export function verifyOfflineLease(
  payloadJson: string,
  signatureB64: string,
  publicKeyRawB64: string
): boolean {
  try {
    // Wrap 32-byte raw Ed25519 public key into SPKI DER header (12 bytes)
    const rawKey = Buffer.from(publicKeyRawB64, "base64");
    const spkiPrefix = Buffer.from("302a300506032b6570032100", "hex");
    const pubKey = createPublicKey({
      key: Buffer.concat([spkiPrefix, rawKey]),
      format: "der",
      type: "spki",
    });
    const sig = Buffer.from(signatureB64, "base64");
    const ok = verify(null, Buffer.from(payloadJson, "utf8"), pubKey, sig);
    if (!ok) return false;
    const parsed = JSON.parse(payloadJson) as { expiresAt?: string };
    if (parsed.expiresAt && new Date(parsed.expiresAt).getTime() < Date.now()) {
      return false;
    }
    return true;
  } catch {
    return false;
  }
}

async function s2sFetch<T = any>(
  cfg: TertautSaasConfig,
  path: string,
  init?: RequestInit
): Promise<T> {
  const res = await fetch(`${cfg.serverUrl}${path}`, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      "x-tertaut-api-key": cfg.apiKey,
      ...(init?.headers || {}),
    },
  });
  const data = await res.json();
  if (!res.ok) throw new Error(data?.message || `HTTP ${res.status}`);
  return data as T;
}

/** 3. Customer 360 & Entitlements Guard */
export async function checkCustomerEntitlement(
  cfg: TertautSaasConfig,
  emailOrId: string,
  entitlementKey: string
) {
  const info = await s2sFetch<any>(
    cfg,
    `/v1/customers/${encodeURIComponent(emailOrId)}/entitlements`
  );
  const activeList: any[] = info?.entitlements || [];
  const match = activeList.find((e) => e.key === entitlementKey && e.status === "ACTIVE");
  return { allowed: Boolean(match), entitlement: match || null, info };
}

/** 4. Issue, Activate, Revoke License (S2S) */
export const issueLicense = (cfg: TertautSaasConfig, customerEmail: string, maxSeats = 1) =>
  s2sFetch(cfg, "/v1/licenses/issue", {
    method: "POST",
    body: JSON.stringify({ appId: cfg.appId, customerEmail, maxSeats, licenseType: "node_locked" }),
  });

export const revokeLicense = (cfg: TertautSaasConfig, licenseId: string) =>
  s2sFetch(cfg, `/v1/licenses/${encodeURIComponent(licenseId)}/revoke`, { method: "POST" });

/** 5. Checkout Session & Coupon Validation */
export const createCheckoutSession = (
  cfg: TertautSaasConfig,
  customerEmail: string,
  priceId?: string,
  couponCode?: string
) =>
  s2sFetch(cfg, "/v1/checkout/session", {
    method: "POST",
    body: JSON.stringify({
      appId: cfg.appId,
      customerEmail,
      paymentMethod: "qris",
      priceId,
      couponCode,
    }),
  });

/** 6. Usage Metering Sync */
export const syncUsageMetric = (
  cfg: TertautSaasConfig,
  licenseId: string,
  metricKey: string,
  delta: number
) =>
  s2sFetch(cfg, "/v1/metering/sync", {
    method: "POST",
    body: JSON.stringify({
      appId: cfg.appId,
      events: [{ licenseId, metricKey, delta, timestamp: new Date().toISOString() }],
    }),
  });

// HTTP Server Demo (Bun.serve)
if (import.meta.main) {
  const cfg = getConfig();
  const port = Number(process.env.PORT || 4000);
  Bun.serve({
    port,
    async fetch(req) {
      const url = new URL(req.url);
      if (req.method === "POST" && url.pathname === "/webhooks/tertaut") {
        const raw = await req.text();
        const sig = req.headers.get("x-tertaut-signature");
        if (!verifyTertautWebhookSignature(raw, sig, cfg.webhookSecret)) {
          return Response.json({ error: "invalid signature" }, { status: 401 });
        }
        const event = JSON.parse(raw);
        console.log("Tertaut webhook received:", event.eventType, event.data);
        return Response.json({ ok: true });
      }
      if (req.method === "GET" && url.pathname === "/api/pro-feature") {
        const email = url.searchParams.get("email") || "";
        if (!email) return Response.json({ error: "email required" }, { status: 400 });
        try {
          const check = await checkCustomerEntitlement(cfg, email, "api_quota_10k");
          if (!check.allowed) return Response.json({ error: "upgrade required" }, { status: 403 });
          return Response.json({
            ok: true,
            feature: "api_quota_10k",
            entitlement: check.entitlement,
          });
        } catch (err: any) {
          return Response.json({ error: err.message }, { status: 502 });
        }
      }
      return Response.json({
        service: "tertaut-node-saas-full-example",
        endpoints: ["POST /webhooks/tertaut", "GET /api/pro-feature?email=andi@studio.id"],
      });
    },
  });
  console.log(`SaaS example listening on http://localhost:${port}`);
}
