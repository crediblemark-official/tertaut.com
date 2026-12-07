import { describe, expect, it } from "bun:test";
import { verifyEd25519LeaseOffline, type SignedLicenseLease } from "../src/index";

function bytesToB64Url(bytes: Uint8Array): string {
  let bin = "";
  for (let i = 0; i < bytes.length; i++) {
    bin += String.fromCharCode(bytes[i]);
  }
  return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/g, "");
}

async function createSignedTestLease(overrides: Record<string, unknown> = {}) {
  const kp = (await crypto.subtle.generateKey({ name: "Ed25519" }, true, [
    "sign",
    "verify",
  ])) as CryptoKeyPair;

  const spki = new Uint8Array(await crypto.subtle.exportKey("spki", kp.publicKey));
  // Raw 32-byte Ed25519 key sits at the tail of the 44-byte SPKI DER envelope
  const rawPub = spki.slice(spki.length - 32);
  const publicKeyB64 = bytesToB64Url(rawPub);

  const now = new Date();
  const exp = new Date(now.getTime() + 7 * 86_400_000);
  const payload = {
    lease_id: "00000000-0000-7000-8000-000000000001",
    license_id: "00000000-0000-7000-8000-000000000002",
    product_id: "00000000-0000-7000-8000-000000000003",
    tenant_id: "app_ts_test",
    license_type: "node_locked",
    hwid: "hwid_ts_01",
    domain: null,
    features: ["pro"],
    entitlements: { pro: true },
    issued_at: now.toISOString(),
    expires_at: exp.toISOString(),
    maintenance_expires_at: null,
    grace_period_days: 7,
    last_verified_at: now.toISOString(),
    ...overrides,
  };

  const payloadBytes = new TextEncoder().encode(JSON.stringify(payload));
  const sig = new Uint8Array(
    await crypto.subtle.sign({ name: "Ed25519" }, kp.privateKey, payloadBytes)
  );

  const lease: SignedLicenseLease = {
    format: "json",
    payload_b64: bytesToB64Url(payloadBytes),
    signature_b64: bytesToB64Url(sig),
  };

  return { lease, publicKeyB64, now, exp };
}

describe("verifyEd25519LeaseOffline", () => {
  it("verifies valid signed JSON lease with matching HWID", async () => {
    const { lease, publicKeyB64 } = await createSignedTestLease();
    const res = await verifyEd25519LeaseOffline(lease, {
      publicKeyB64,
      currentHwid: "hwid_ts_01",
    });
    expect(res.valid).toBe(true);
    expect(res.inGracePeriod).toBe(false);
    expect(res.payload?.features).toEqual(["pro"]);
  });

  it("rejects mismatched HWID or tampered signature", async () => {
    const { lease, publicKeyB64 } = await createSignedTestLease();
    const hwidFail = await verifyEd25519LeaseOffline(lease, {
      publicKeyB64,
      currentHwid: "hwid_wrong",
    });
    expect(hwidFail.valid).toBe(false);
    expect(hwidFail.reason).toBe("HWID_MISMATCH");

    const sigFail = await verifyEd25519LeaseOffline(
      { ...lease, signature_b64: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA" },
      { publicKeyB64, currentHwid: "hwid_ts_01" }
    );
    expect(sigFail.valid).toBe(false);
    expect(sigFail.reason).toBe("INVALID_SIGNATURE");
  });

  it("handles grace period and hard expiry", async () => {
    const { lease, publicKeyB64, exp } = await createSignedTestLease();
    const inGrace = await verifyEd25519LeaseOffline(lease, {
      publicKeyB64,
      currentHwid: "hwid_ts_01",
      nowMs: exp.getTime() + 2 * 86_400_000,
    });
    expect(inGrace.valid).toBe(true);
    expect(inGrace.inGracePeriod).toBe(true);

    const expired = await verifyEd25519LeaseOffline(lease, {
      publicKeyB64,
      currentHwid: "hwid_ts_01",
      nowMs: exp.getTime() + 10 * 86_400_000,
    });
    expect(expired.valid).toBe(false);
    expect(expired.reason).toBe("EXPIRED_LEASE");
  });
});
