import { describe, expect, it } from "bun:test";
import { Tertaut } from "../src/index";

describe("@tertaut/sdk v3 contract alignment", () => {
  it("routes licensing & checkout calls to /v1/* with hwidHash", async () => {
    const calls: Array<{ url: string; body: Record<string, unknown> | null }> = [];
    const origFetch = globalThis.fetch;
    globalThis.fetch = (async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = typeof input === "string" ? input : input.toString();
      const body = init?.body ? JSON.parse(String(init.body)) : null;
      calls.push({ url, body });
      return new Response(
        JSON.stringify({
          signedLease: { format: "json", payload_b64: "", signature_b64: "" },
          publicKeyB64: "abc",
          leaseKey: "lk_1",
          released: true,
          checkoutUrl: "https://tertaut.com/pay/demo",
        }),
        { status: 200, headers: { "content-type": "application/json" } }
      );
    }) as typeof fetch;

    try {
      const sdk = new Tertaut({
        apiKey: "tt_test_123",
        appId: "app_demo",
        baseUrl: "https://tertaut.com",
      });

      await sdk.licensing.activate({ licenseKey: "TT-1111-2222-3333", hwid: "hwid_abc" });
      await sdk.licensing.heartbeat({
        licenseKey: "TT-1111-2222-3333",
        hwid: "hwid_abc",
        leaseKey: "lk_1",
      });
      await sdk.licensing.deactivate({ licenseKey: "TT-1111-2222-3333", hwid: "hwid_abc" });
      await sdk.licensing.airgapExchange("TAUT-REQ-123");
      await sdk.checkout({ customerEmail: "u@example.com", autoRedirect: false });

      expect(calls[0].url).toBe("https://tertaut.com/v1/licenses/activate");
      expect(calls[0].body?.hwidHash).toBe("hwid_abc");
      expect(calls[0].body?.format).toBe("json");

      expect(calls[1].url).toBe("https://tertaut.com/v1/licenses/floating/heartbeat");
      expect(calls[1].body?.hwidHash).toBe("hwid_abc");

      expect(calls[2].url).toBe("https://tertaut.com/v1/licenses/floating/release");
      expect(calls[2].body?.hwidHash).toBe("hwid_abc");

      expect(calls[3].url).toBe("https://tertaut.com/v1/licenses/airgap/exchange");
      expect(calls[3].body?.format).toBe("json");

      expect(calls[4].url).toBe("https://tertaut.com/v1/checkout/session");
      expect(calls[4].body?.appId).toBe("app_demo");
    } finally {
      globalThis.fetch = origFetch;
    }
  });

  it("queries customer entitlements via getCustomerInfo and hasEntitlement", async () => {
    const calls: Array<{ url: string; headers: Record<string, string> }> = [];
    const origFetch = globalThis.fetch;
    globalThis.fetch = (async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = typeof input === "string" ? input : input.toString();
      const hdrs = (init?.headers || {}) as Record<string, string>;
      calls.push({ url, headers: hdrs });
      return new Response(
        JSON.stringify({
          customer: { email: "budi@acme.id", appId: "app_demo" },
          entitlements: [
            {
              id: "ce_1",
              entitlementId: "ent_1",
              key: "pro_features",
              name: "Pro",
              status: "ACTIVE",
            },
            {
              id: "ce_2",
              entitlementId: "ent_2",
              key: "old_addon",
              name: "Old",
              status: "REVOKED",
            },
          ],
          licenses: [],
          creditBalance: 5000,
        }),
        { status: 200, headers: { "content-type": "application/json" } }
      );
    }) as typeof fetch;

    try {
      const sdk = new Tertaut({
        apiKey: "tt_test_123",
        appId: "app_demo",
        baseUrl: "https://tertaut.com",
      });

      const info = await sdk.getCustomerInfo("budi@acme.id");
      expect(info.creditBalance).toBe(5000);
      expect(calls[0].url).toBe("https://tertaut.com/v1/customers/budi%40acme.id/entitlements");
      expect(calls[0].headers["x-tertaut-api-key"]).toBe("tt_test_123");

      expect(await sdk.hasEntitlement("budi@acme.id", "pro_features")).toBe(true);
      expect(await sdk.hasEntitlement("budi@acme.id", "old_addon")).toBe(false);
      expect(await sdk.hasEntitlement("budi@acme.id", "missing_key")).toBe(false);
    } finally {
      globalThis.fetch = origFetch;
    }
  });

  it("supports getPaymentStatus, checkout testMode forwarding, and s2s product sync", async () => {
    const calls: Array<{
      url: string;
      method: string;
      headers: Record<string, string>;
      body: any;
    }> = [];
    const origFetch = globalThis.fetch;
    globalThis.fetch = (async (input: RequestInfo | URL, init?: RequestInit) => {
      const url = typeof input === "string" ? input : input.toString();
      const hdrs = (init?.headers || {}) as Record<string, string>;
      const body = init?.body ? JSON.parse(String(init.body)) : null;
      calls.push({ url, method: init?.method || "GET", headers: hdrs, body });
      return new Response(
        JSON.stringify({
          success: true,
          transactionId: "tx_123",
          paymentStatus: "PAID",
          licenseKey: "TT-TEST-1111",
          verified: true,
        }),
        { status: 200, headers: { "content-type": "application/json" } }
      );
    }) as typeof fetch;

    try {
      const sdk = new Tertaut({
        apiKey: "tt_test_realkey",
        appId: "app_demo",
        baseUrl: "https://tertaut.com",
      });

      const status = await sdk.getPaymentStatus("tx_123", "tkt_abc");
      expect(status.paymentStatus).toBe("PAID");
      expect(calls[0].url).toBe("https://tertaut.com/v1/checkout/status/tx_123?ticket=tkt_abc");

      await sdk.checkout({ customerEmail: "dev@acme.id", testMode: true, autoRedirect: false });
      expect(calls[1].body?.testMode).toBe(true);
      expect(calls[1].headers["x-tertaut-api-key"]).toBe("tt_test_realkey");

      await sdk.s2s.products.verify();
      expect(calls[2].url).toBe("https://tertaut.com/v1/products/app_demo/verify");
      expect(calls[2].headers["x-tertaut-api-key"]).toBe("tt_test_realkey");

      await sdk.s2s.products.sync({ webhookUrl: "https://acme.id/wh" });
      expect(calls[3].url).toBe("https://tertaut.com/v1/products/app_demo/sync");
      expect(calls[3].method).toBe("POST");
    } finally {
      globalThis.fetch = origFetch;
    }
  });
});
