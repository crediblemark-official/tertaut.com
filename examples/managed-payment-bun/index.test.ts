import { describe, expect, test } from "bun:test";
import { Tertaut } from "../../packages/sdk/src/index";
import { handleWebhookRequest } from "./index";

describe("managed-payment-bun example", () => {
  test("initializes Tertaut client with mp_test_ key without appId", () => {
    const client = new Tertaut({
      apiKey: "mp_test_1234567890",
      baseUrl: "http://localhost:8080",
    });
    expect(client.environment).toBe("sandbox");
    expect(typeof client.payments.create).toBe("function");
    expect(typeof client.payments.get).toBe("function");
    expect(typeof client.payments.list).toBe("function");
    expect(typeof client.payments.simulate).toBe("function");
  });

  test("verifies valid x-tertaut-signature and rejects tampered webhook body", async () => {
    const secret = "whsec_test_secret";
    const body = JSON.stringify({
      event_type: "payment.succeeded",
      data: { payment_id: "mpay_123", order_id: "ORD-1", amount: 50000, status: "paid" },
    });
    const hasher = new Bun.CryptoHasher("sha256", secret);
    hasher.update(body);
    const sig = hasher.digest("hex");

    const validRes = await handleWebhookRequest(body, sig, secret);
    expect(validRes.ok).toBe(true);
    expect(validRes.status).toBe(200);
    expect(validRes.eventType).toBe("payment.succeeded");

    const invalidRes = await handleWebhookRequest(body + " ", sig, secret);
    expect(invalidRes.ok).toBe(false);
    expect(invalidRes.status).toBe(401);
  });
});
