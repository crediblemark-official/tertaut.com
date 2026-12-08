import { describe, expect, it } from "bun:test";
import { createHmac, generateKeyPairSync, sign } from "node:crypto";
import { verifyOfflineLease, verifyTertautWebhookSignature } from "./index";

describe("node-saas-full example helpers", () => {
  it("verifies valid HMAC-SHA256 webhook signatures and rejects tampered payloads", () => {
    const secret = "whsec_test_123";
    const body = JSON.stringify({ eventType: "license.issued", appId: "app_demo_saas" });
    const sig = createHmac("sha256", secret).update(body).digest("hex");

    expect(verifyTertautWebhookSignature(body, `sha256=${sig}`, secret)).toBe(true);
    expect(verifyTertautWebhookSignature(body, sig, secret)).toBe(true);
    expect(verifyTertautWebhookSignature(`${body} `, sig, secret)).toBe(false);
    expect(verifyTertautWebhookSignature(body, sig, "wrong_secret")).toBe(false);
  });

  it("verifies valid Ed25519 offline leases and rejects expired or tampered ones", () => {
    const { publicKey, privateKey } = generateKeyPairSync("ed25519");
    const pubRawB64 = publicKey
      .export({ type: "spki", format: "der" })
      .subarray(-32)
      .toString("base64");

    const validPayload = JSON.stringify({
      licenseId: "lic_123",
      expiresAt: new Date(Date.now() + 60_000).toISOString(),
    });
    const validSig = sign(null, Buffer.from(validPayload, "utf8"), privateKey).toString("base64");
    expect(verifyOfflineLease(validPayload, validSig, pubRawB64)).toBe(true);
    expect(verifyOfflineLease(`${validPayload} `, validSig, pubRawB64)).toBe(false);

    const expiredPayload = JSON.stringify({
      licenseId: "lic_123",
      expiresAt: new Date(Date.now() - 60_000).toISOString(),
    });
    const expiredSig = sign(null, Buffer.from(expiredPayload, "utf8"), privateKey).toString(
      "base64"
    );
    expect(verifyOfflineLease(expiredPayload, expiredSig, pubRawB64)).toBe(false);
  });
});
