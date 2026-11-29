import { describe, it, expect, beforeAll, afterAll, spyOn } from "bun:test";
import { setupTestAuth } from "../setup";
import { app } from "../../index";
import { db } from "../../db";
import {
  apps,
  builders,
  coupons,
  licenses,
  transactions,
  webhookDeliveries,
  webhookEndpoints,
} from "../../db/schema";
import { eq, and } from "drizzle-orm";
import { randomBytes } from "crypto";
import { ensureLiveGatewaySafe } from "../../routes/checkout/session";
import { xenditGateway } from "../../services/payments/gateways/xenditGateway";

setupTestAuth();

describe("Builder PG-Like MoR Checkout & Sandbox Flows", () => {
  const runSuffix = randomBytes(4).toString("hex");
  let builder: typeof builders.$inferSelect;
  let sandboxApp: typeof apps.$inferSelect;
  let webhookEp: typeof webhookEndpoints.$inferSelect;
  let coupon: typeof coupons.$inferSelect;

  beforeAll(async () => {
    const [b] = await db
      .insert(builders)
      .values({
        name: `PG Sandbox Builder ${runSuffix}`,
        email: `pg_sandbox_${runSuffix}@test.invalid`,
        apiKey: `tt_test_${runSuffix}`,
        secretApiKey: `tt_secret_test_${runSuffix}`,
      })
      .returning();
    builder = b;

    const [createdApp] = await db
      .insert(apps)
      .values({
        id: `app_pg_sb_${runSuffix}`,
        builderId: builder.id,
        apiKey: `tt_test_app_${runSuffix}`,
        name: `PG Flow App ${runSuffix}`,
        slug: `pg-flow-${runSuffix}`,
        mode: "sandbox",
        targetPrice: 100_000,
      })
      .returning();
    sandboxApp = createdApp;

    const [createdCoupon] = await db
      .insert(coupons)
      .values({
        id: `cpn_pg_sb_${runSuffix}`,
        appId: sandboxApp.id,
        code: `SAVE20_${runSuffix.toUpperCase()}`,
        discountPercent: 20,
        maxRedemptions: 5,
        redemptionCount: 0,
        isActive: true,
      })
      .returning();
    coupon = createdCoupon;

    const [ep] = await db
      .insert(webhookEndpoints)
      .values({
        id: `whk_pg_sb_${runSuffix}`,
        builderId: builder.id,
        url: "http://127.0.0.1:9/webhook-pg-sandbox",
        secret: `whsec_${runSuffix}`,
        events: ["payment.success", "payment.failed", "license.issued"],
        isActive: true,
      })
      .returning();
    webhookEp = ep;
  });

  afterAll(async () => {
    await db.delete(webhookDeliveries).where(eq(webhookDeliveries.endpointId, webhookEp.id));
    await db.delete(webhookEndpoints).where(eq(webhookEndpoints.id, webhookEp.id));
    await db.delete(licenses).where(eq(licenses.appId, sandboxApp.id));
    await db.delete(transactions).where(eq(transactions.appId, sandboxApp.id));
    await db.delete(coupons).where(eq(coupons.appId, sandboxApp.id));
    await db.delete(apps).where(eq(apps.id, sandboxApp.id));
    await db.delete(builders).where(eq(builders.id, builder.id));
  });

  it("Hosted Checkout (Sandbox): membuat sesi TERTAUT_PAY tanpa paymentRail, mengikat QRIS via select-method, lalu lunas & menerbitkan lisensi", async () => {
    const createRes = await app.handle(
      new Request("http://localhost:8081/api/v1/checkout/session", {
        method: "POST",
        headers: {
          "content-type": "application/json",
          authorization: `Bearer ${builder.secretApiKey}`,
        },
        body: JSON.stringify({
          appId: sandboxApp.id,
          customerEmail: `hosted_${runSuffix}@buyer.invalid`,
        }),
      })
    );
    expect(createRes.status).toBe(200);
    const created: any = await createRes.json();
    expect(created.success).toBe(true);
    expect(created.mode).toBe("sandbox");
    expect(created.paymentGateway).toBe("sandbox");
    expect(created.checkoutFlow).toBe("hosted");
    expect(created.needsMethodSelection).toBe(true);
    expect(created.checkoutUrl).toContain(`/pay/${sandboxApp.slug}`);
    expect(created.checkoutUrl).toContain("ticket=");

    const txBefore = await db.query.transactions.findFirst({
      where: eq(transactions.id, created.transactionId),
    });
    expect(txBefore?.paymentChannel).toBe("TERTAUT_PAY");
    expect(txBefore?.paymentProvider).toBe("sandbox");

    const statusBeforeRes = await app.handle(
      new Request(
        `http://localhost:8081/api/v1/checkout/status/${created.transactionId}?ticket=${encodeURIComponent(created.ticket)}`
      )
    );
    expect(statusBeforeRes.status).toBe(200);
    const statusBefore: any = await statusBeforeRes.json();
    expect(statusBefore.needsMethodSelection).toBe(true);
    expect(statusBefore.paymentRail).toBeUndefined();

    // Pembeli memilih QRIS + kupon di halaman Hosted Checkout /pay/:slug untuk transaksi yang sama
    const selectRes = await app.handle(
      new Request(
        `http://localhost:8081/api/v1/checkout/session/${created.transactionId}/select-method`,
        {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({
            ticket: created.ticket,
            paymentRail: "qris",
            couponCode: coupon.code,
          }),
        }
      )
    );
    expect(selectRes.status).toBe(200);
    const selected: any = await selectRes.json();
    expect(selected.success).toBe(true);
    expect(selected.transactionId).toBe(created.transactionId);
    expect(selected.paymentRail).toBe("qris");
    expect(selected.qrDataUrl).toContain("data:image/png;base64");
    expect(selected.amount).toBe(80_000);
    expect(selected.platformFee).toBe(4_000);

    // Simulasikan pembayaran berhasil di sandbox
    const simRes = await app.handle(
      new Request("http://localhost:8081/api/v1/sandbox/simulate-payment", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          transactionId: created.transactionId,
          ticket: created.ticket,
          scenario: "PAID",
        }),
      })
    );
    expect(simRes.status).toBe(200);
    const simJson: any = await simRes.json();
    expect(simJson.success).toBe(true);
    expect(simJson.paymentStatus).toBe("PAID");
    expect(simJson.licenseKey).toMatch(/^TT-/);

    const txAfter = await db.query.transactions.findFirst({
      where: eq(transactions.id, created.transactionId),
    });
    expect(txAfter?.paymentStatus).toBe("PAID");
    expect(txAfter?.licenseId).toBeTruthy();

    const successDelivery = await db.query.webhookDeliveries.findFirst({
      where: and(
        eq(webhookDeliveries.endpointId, webhookEp.id),
        eq(webhookDeliveries.event, "payment.success")
      ),
    });
    expect(successDelivery).toBeDefined();
  });

  it("Custom UI Checkout (Sandbox): mendukung skenario FAILED dengan rollback kupon & webhook payment.failed", async () => {
    const beforeCoupon = await db.query.coupons.findFirst({
      where: eq(coupons.id, coupon.id),
    });
    const baseCount = beforeCoupon?.redemptionCount ?? 0;

    const createRes = await app.handle(
      new Request("http://localhost:8081/api/v1/checkout/session", {
        method: "POST",
        headers: {
          "content-type": "application/json",
          authorization: `Bearer ${builder.secretApiKey}`,
        },
        body: JSON.stringify({
          appId: sandboxApp.id,
          customerEmail: `custom_fail_${runSuffix}@buyer.invalid`,
          paymentRail: "va",
          vaBank: "BCA",
          couponCode: coupon.code,
        }),
      })
    );
    expect(createRes.status).toBe(200);
    const created: any = await createRes.json();
    expect(created.checkoutFlow).toBe("custom");
    expect(created.paymentGateway).toBe("sandbox");
    expect(created.paymentRail).toBe("va");
    expect(created.paymentCode).toBeTruthy();

    const claimedCoupon = await db.query.coupons.findFirst({
      where: eq(coupons.id, coupon.id),
    });
    expect(claimedCoupon?.redemptionCount).toBe(baseCount + 1);

    const failRes = await app.handle(
      new Request("http://localhost:8081/api/v1/sandbox/simulate-payment", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          transactionId: created.transactionId,
          ticket: created.ticket,
          scenario: "FAILED",
          failureReason: "INSUFFICIENT_FUNDS",
        }),
      })
    );
    expect(failRes.status).toBe(200);
    const failJson: any = await failRes.json();
    expect(failJson.success).toBe(true);
    expect(failJson.paymentStatus).toBe("FAILED");
    expect(failJson.failureReason).toBe("INSUFFICIENT_FUNDS");

    const txAfter = await db.query.transactions.findFirst({
      where: eq(transactions.id, created.transactionId),
    });
    expect(txAfter?.paymentStatus).toBe("FAILED");

    const rolledBackCoupon = await db.query.coupons.findFirst({
      where: eq(coupons.id, coupon.id),
    });
    expect(rolledBackCoupon?.redemptionCount).toBe(baseCount);

    const failedDelivery = await db.query.webhookDeliveries.findFirst({
      where: and(
        eq(webhookDeliveries.endpointId, webhookEp.id),
        eq(webhookDeliveries.event, "payment.failed")
      ),
    });
    expect(failedDelivery).toBeDefined();
  });

  it("Custom UI Checkout (Sandbox): mendukung skenario EXPIRED", async () => {
    const createRes = await app.handle(
      new Request("http://localhost:8081/api/v1/checkout/session", {
        method: "POST",
        headers: {
          "content-type": "application/json",
          authorization: `Bearer ${builder.secretApiKey}`,
        },
        body: JSON.stringify({
          appId: sandboxApp.id,
          customerEmail: `custom_exp_${runSuffix}@buyer.invalid`,
          paymentRail: "retail",
          retailOutlet: "ALFAMART",
        }),
      })
    );
    expect(createRes.status).toBe(200);
    const created: any = await createRes.json();

    const expRes = await app.handle(
      new Request("http://localhost:8081/api/v1/sandbox/simulate-payment", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          transactionId: created.transactionId,
          ticket: created.ticket,
          scenario: "EXPIRED",
        }),
      })
    );
    expect(expRes.status).toBe(200);
    const expJson: any = await expRes.json();
    expect(expJson.success).toBe(true);
    expect(expJson.paymentStatus).toBe("EXPIRED");

    const txAfter = await db.query.transactions.findFirst({
      where: eq(transactions.id, created.transactionId),
    });
    expect(txAfter?.paymentStatus).toBe("EXPIRED");
  });

  it("Hosted Checkout dengan kupon pra-terpasang: status mengembalikan listPrice & kupon, dan select-method removeCoupon mengembalikan nominal penuh", async () => {
    const beforeCoupon = await db.query.coupons.findFirst({ where: eq(coupons.id, coupon.id) });
    const baseCount = beforeCoupon?.redemptionCount ?? 0;

    const createRes = await app.handle(
      new Request("http://localhost:8081/api/v1/checkout/session", {
        method: "POST",
        headers: {
          "content-type": "application/json",
          authorization: `Bearer ${builder.secretApiKey}`,
        },
        body: JSON.stringify({
          appId: sandboxApp.id,
          customerEmail: `hosted_cpn_${runSuffix}@buyer.invalid`,
          couponCode: coupon.code,
        }),
      })
    );
    expect(createRes.status).toBe(200);
    const created: any = await createRes.json();
    expect(created.amount).toBe(80_000);
    expect(created.listPrice).toBe(100_000);

    const statusRes = await app.handle(
      new Request(
        `http://localhost:8081/api/v1/checkout/status/${created.transactionId}?ticket=${encodeURIComponent(created.ticket)}`
      )
    );
    expect(statusRes.status).toBe(200);
    const statusJson: any = await statusRes.json();
    expect(statusJson.amount).toBe(80_000);
    expect(statusJson.listPrice).toBe(100_000);
    expect(statusJson.discountAmount).toBe(20_000);
    expect(statusJson.discountPercent).toBe(20);
    expect(statusJson.couponCode).toBe(coupon.code);

    // Pembeli menghapus kupon sebelum memilih VA di /pay/:slug
    const selectRes = await app.handle(
      new Request(
        `http://localhost:8081/api/v1/checkout/session/${created.transactionId}/select-method`,
        {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({
            ticket: created.ticket,
            paymentRail: "va",
            vaBank: "MANDIRI",
            removeCoupon: true,
          }),
        }
      )
    );
    expect(selectRes.status).toBe(200);
    const selected: any = await selectRes.json();
    expect(selected.amount).toBe(100_000);
    expect(selected.discountAmount).toBe(0);
    expect(selected.couponCode).toBeUndefined();

    const afterCoupon = await db.query.coupons.findFirst({ where: eq(coupons.id, coupon.id) });
    expect(afterCoupon?.redemptionCount).toBe(baseCount);
  });

  it("Guard Live vs Sandbox: menolak aplikasi live memakai Xendit Sandbox di produksi", async () => {
    const spy = spyOn(xenditGateway, "isSandboxConfigured").mockResolvedValueOnce(true);
    try {
      const result = await ensureLiveGatewaySafe(false, "xendit", true);
      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.status).toBe(503);
        expect(result.errorCode).toBe("PAYMENT_GATEWAY_IN_SANDBOX_MODE");
      }
    } finally {
      spy.mockRestore();
    }
  });
});
