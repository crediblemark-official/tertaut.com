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
});
