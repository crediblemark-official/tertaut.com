export interface SignedLicenseLease {
  format: "json" | "message_pack";
  payload_b64: string;
  signature_b64: string;
}

export interface LicenseLeasePayload {
  lease_id: string;
  license_id: string;
  product_id: string;
  tenant_id: string;
  license_type: string;
  hwid?: string | null;
  domain?: string | null;
  features: string[];
  entitlements: Record<string, unknown>;
  issued_at: string;
  expires_at?: string | null;
  maintenance_expires_at?: string | null;
  grace_period_days: number;
  last_verified_at: string;
}

export interface OfflineVerifyOptions {
  publicKeyB64: string;
  currentHwid?: string;
  currentDomain?: string;
  nowMs?: number;
}

export interface OfflineVerifyResult {
  valid: boolean;
  inGracePeriod: boolean;
  payload?: LicenseLeasePayload;
  reason?: string;
}

function b64UrlToBytes(input: string): Uint8Array {
  const pad = input.length % 4 === 0 ? "" : "=".repeat(4 - (input.length % 4));
  const b64 = input.trim().replace(/-/g, "+").replace(/_/g, "/") + pad;
  const bin = atob(b64);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) {
    out[i] = bin.charCodeAt(i);
  }
  return out;
}

// SPKI DER prefix for raw 32-byte Ed25519 public key (RFC 8410)
const ED25519_SPKI_PREFIX = new Uint8Array([
  0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
]);

export async function verifyEd25519LeaseOffline(
  lease: SignedLicenseLease,
  opts: OfflineVerifyOptions
): Promise<OfflineVerifyResult> {
  if (lease.format !== "json") {
    return { valid: false, inGracePeriod: false, reason: "USE_JSON_FORMAT_FOR_JS_SDK" };
  }

  const rawPub = b64UrlToBytes(opts.publicKeyB64);
  if (rawPub.length !== 32) {
    return { valid: false, inGracePeriod: false, reason: "INVALID_PUBLIC_KEY" };
  }

  const spki = new Uint8Array(ED25519_SPKI_PREFIX.length + rawPub.length);
  spki.set(ED25519_SPKI_PREFIX, 0);
  spki.set(rawPub, ED25519_SPKI_PREFIX.length);

  const key = await globalThis.crypto.subtle.importKey(
    "spki",
    spki as BufferSource,
    { name: "Ed25519" },
    false,
    ["verify"]
  );

  const payloadBytes = b64UrlToBytes(lease.payload_b64);
  const sigBytes = b64UrlToBytes(lease.signature_b64);

  const sigOk = await globalThis.crypto.subtle.verify(
    { name: "Ed25519" },
    key,
    sigBytes as BufferSource,
    payloadBytes as BufferSource
  );
  if (!sigOk) {
    return { valid: false, inGracePeriod: false, reason: "INVALID_SIGNATURE" };
  }

  const payload = JSON.parse(new TextDecoder().decode(payloadBytes)) as LicenseLeasePayload;

  if (payload.hwid && payload.hwid !== opts.currentHwid) {
    return { valid: false, inGracePeriod: false, reason: "HWID_MISMATCH" };
  }

  if (payload.domain && payload.domain.toLowerCase() !== opts.currentDomain?.toLowerCase()) {
    return { valid: false, inGracePeriod: false, reason: "DOMAIN_MISMATCH" };
  }

  const now = opts.nowMs ?? Date.now();
  let inGracePeriod = false;
  if (payload.expires_at) {
    const expMs = Date.parse(payload.expires_at);
    if (now > expMs) {
      const graceMs = (payload.grace_period_days || 0) * 86_400_000;
      if (now <= expMs + graceMs) {
        inGracePeriod = true;
      } else {
        return { valid: false, inGracePeriod: false, reason: "EXPIRED_LEASE" };
      }
    }
  }

  return { valid: true, inGracePeriod, payload };
}
