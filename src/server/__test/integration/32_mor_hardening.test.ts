import { describe, it, expect, beforeAll, afterAll, spyOn } from "bun:test";
import { setupTestAuth, authCookie } from "../setup";
import { app } from "../../index";
import { db } from "../../db";
import {
  apps,
  builders,
  coupons,
  licenses,
  morLedgerEntries,
  paymentOperations,
  platformSettings,
  transactions,
} from "../../db/schema";
import { eq, and } from "drizzle-orm";
import { xenditGateway } from "../../services/payments/gateways/xenditGateway";
import { fulfillPaymentTransaction } from "../../routes/webhook/fulfill";
import { handleDisburse } from "../../routes/apps/disburse";
import { handleBatchPayout } from "../../routes/panel/payouts";
import { handlePanelBuilders } from "../../routes/panel/builders";
import { requestRefund } from "../../services/payments/refunds";
import { submitPayout } from "../../services/payments/payouts";
import { handleXenditInvoiceWebhook } from "../../routes/webhook/xendit";
import { XenditService } from "../../services/payments/xendit";
import { createPollTicket } from "../../utils/pollTicket";
import { randomBytes } from "crypto";

setupTestAuth();

describe("MoR Financial Hardening & Architecture Fixes", () => {
  const runSuffix = randomBytes(4).toString("hex");
  let builder: typeof builders.$inferSelect;
  let liveApp: typeof apps.$inferSelect;
  let subApp: typeof apps.$inferSelect;
  let secondApp: typeof apps.$inferSelect;
  let sandboxApp: typeof apps.$inferSelect;
  const createdOpIds: string[] = [];

  beforeAll(async () => {
    const [b] = await db
      .insert(builders)
      .values({
        name: `MoR Builder ${runSuffix}`,
        email: `mor_hardening_${runSuffix}@test.invalid`,
        apiKey: `tt_test_${runSuffix}`,
        secretApiKey: `tt_secret_${runSuffix}`,
        disbursementAccount: {
          bankCode: "BCA",
          accountNumber: "1234567890",
          accountHolderName: `MoR Builder ${runSuffix}`,
        },
      })
      .returning();
    builder = b!;

    const [lApp] = await db
      .insert(apps)
      .values({
        id: `app_mor_live_${runSuffix}`,
        builderId: builder.id,
        name: "MoR Live App",
        slug: `mor-live-${runSuffix}`,
        mode: "live",
        targetPrice: 100000,
        pricingType: "one_time",
      })
      .returning();
    liveApp = lApp!;

    const [sApp] = await db
      .insert(apps)
      .values({
        id: `app_mor_sub_${runSuffix}`,
        builderId: builder.id,
        name: "MoR Sub App",
        slug: `mor-sub-${runSuffix}`,
        mode: "live",
        targetPrice: 100000,
        pricingType: "subscription",
        billingPeriod: "monthly",
      })
      .returning();
    subApp = sApp!;

    const [app2] = await db
      .insert(apps)
      .values({
        id: `app_mor_two_${runSuffix}`,
        builderId: builder.id,
        name: "MoR Second App",
        slug: `mor-two-${runSuffix}`,
        mode: "live",
        targetPrice: 80000,
        pricingType: "one_time",
      })
      .returning();
    secondApp = app2!;

    const [sbApp] = await db
      .insert(apps)
      .values({
        id: `app_mor_sb_${runSuffix}`,
        builderId: builder.id,
        name: "MoR Sandbox App",
        slug: `mor-sb-${runSuffix}`,
        mode: "sandbox",
        targetPrice: 500000,
        pricingType: "one_time",
      })
      .returning();
    sandboxApp = sbApp!;
  });

  afterAll(async () => {
    await db
      .insert(platformSettings)
      .values({ key: "platform_fee_percent", value: "5", updatedAt: new Date() })
      .onConflictDoUpdate({
        target: platformSettings.key,
        set: { value: "5", updatedAt: new Date() },
      });
    await db
      .insert(platformSettings)
      .values({ key: "payout_hold_days", value: "0", updatedAt: new Date() })
      .onConflictDoUpdate({
        target: platformSettings.key,
        set: { value: "0", updatedAt: new Date() },
      });
    for (const opId of createdOpIds) {
      await db.delete(paymentOperations).where(eq(paymentOperations.id, opId));
    }
    await db.delete(builders).where(eq(builders.id, builder.id));
  });

  it("applies platform_fee_percent from platform_settings & calculates listPrice + estimatedGatewayFee", async () => {
    await db
      .insert(platformSettings)
      .values({ key: "platform_fee_percent", value: "10", updatedAt: new Date() })
      .onConflictDoUpdate({
        target: platformSettings.key,
        set: { value: "10", updatedAt: new Date() },
      });

    const code = `MOR20_${runSuffix.toUpperCase()}`;
    await db.insert(coupons).values({
      id: `cpn_mor_${runSuffix}`,
      appId: liveApp.id,
      code,
      discountPercent: 20,
      isActive: true,
    });

    const spyOrder = spyOn(xenditGateway, "createOrder").mockResolvedValueOnce({
      orderId: `pr-mor-${runSuffix}`,
      checkoutUrl: "https://checkout.xendit.co/test",
      paymentRail: "va",
      vaBank: "BCA",
      paymentCode: "390100000001",
      scenario: "API",
    });

    try {
      const res = await app.handle(
        new Request("http://localhost:8081/api/v1/checkout/session", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            appId: liveApp.id,
            customerEmail: `buyer_${runSuffix}@test.invalid`,
            customerName: "Budi Santoso",
            paymentRail: "va",
            vaBank: "BCA",
            couponCode: code,
          }),
        })
      );
      expect(res.status).toBe(200);
      const json: any = await res.json();
      expect(json.amount).toBe(80000);
      expect(json.platformFee).toBe(8000); // 10% from DB setting, not hardcoded 5%
      expect(json.netDisbursementAmount).toBe(57570); // 80.000 - 8.000 (10%) - 14.430 (VA Xendit)
      expect(spyOrder.mock.calls[0]?.[0]?.customerName).toBe("Budi Santoso");

      const txRow = await db.query.transactions.findFirst({
        where: eq(transactions.id, json.transactionId),
      });
      expect(txRow?.estimatedGatewayFee).toBe(14430);

      const invRes = await app.handle(
        new Request(
          `http://localhost:8081/api/v1/checkout/invoice/${json.transactionId}?ticket=${encodeURIComponent(json.ticket)}`
        )
      );
      expect(invRes.status).toBe(200);
      const invJson: any = await invRes.json();
      expect(invJson.invoice.financials.listPrice).toBe(100000);
      expect(invJson.invoice.financials.discountAmount).toBe(20000);
      expect(invJson.invoice.financials.grossAmount).toBe(80000);
      expect(invJson.invoice.financials.isPkp).toBe(false);
    } finally {
      spyOrder.mockRestore();
      await db
        .update(platformSettings)
        .set({ value: "5", updatedAt: new Date() })
        .where(eq(platformSettings.key, "platform_fee_percent"));
    }
  });

  it("allows duplicate coupon codes across different apps", async () => {
    const sharedCode = `SHARED_${runSuffix.toUpperCase()}`;
    const res1 = await app.handle(
      new Request("http://localhost:8081/api/v1/coupons", {
        method: "POST",
        headers: { "Content-Type": "application/json", cookie: authCookie },
        body: JSON.stringify({ appId: liveApp.id, code: sharedCode, discountPercent: 15 }),
      })
    );
    expect(res1.status).toBe(200);

    const res2 = await app.handle(
      new Request("http://localhost:8081/api/v1/coupons", {
        method: "POST",
        headers: { "Content-Type": "application/json", cookie: authCookie },
        body: JSON.stringify({ appId: secondApp.id, code: sharedCode, discountPercent: 25 }),
      })
    );
    expect(res2.status).toBe(200);
  });

  it("preserves initial license transactionId on subscription renewal & handles renewal refund cleanly", async () => {
    const email = `sub_buyer_${runSuffix}@test.invalid`;
    const tx1Id = `tx_sub1_${runSuffix}`;
    const tx2Id = `tx_sub2_${runSuffix}`;

    const [tx1] = await db
      .insert(transactions)
      .values({
        id: tx1Id,
        appId: subApp.id,
        builderId: builder.id,
        mode: "live",
        paymentProvider: "xendit",
        providerReferenceId: `pr-${tx1Id}`,
        xenditExternalId: `ext_${tx1Id}`,
        customerEmail: email,
        grossAmount: 100000,
        platformFee: 5000,
        netAmount: 95000,
        paymentStatus: "PENDING",
        disbursementStatus: "PENDING",
        grantDays: 30,
      })
      .returning();

    const f1 = await fulfillPaymentTransaction(tx1, "QRIS");
    expect(f1.status).toBe("success");
    const initialKey = f1.licenseKey!;

    const [tx2] = await db
      .insert(transactions)
      .values({
        id: tx2Id,
        appId: subApp.id,
        builderId: builder.id,
        mode: "live",
        paymentProvider: "xendit",
        providerReferenceId: `pr-${tx2Id}`,
        xenditExternalId: `ext_${tx2Id}`,
        customerEmail: email,
        grossAmount: 100000,
        platformFee: 5000,
        netAmount: 95000,
        paymentStatus: "PENDING",
        disbursementStatus: "PENDING",
        grantDays: 30,
      })
      .returning();

    const f2 = await fulfillPaymentTransaction(tx2, "QRIS");
    expect(f2.status).toBe("success");
    expect(f2.licenseKey).toBe(initialKey);

    // Original transaction still resolves licenseKey via tx.licenseId / licenses.transactionId
    const inv1 = await app.handle(
      new Request(
        `http://localhost:8081/api/v1/checkout/invoice/${tx1Id}?ticket=${encodeURIComponent(createPollTicket(tx1Id))}`
      )
    );
    expect(inv1.status).toBe(200);
    const inv1Json: any = await inv1.json();
    expect(inv1Json.invoice.licenseKey).toBe(initialKey);

    // Refunding the renewal (tx2) reduces expiresAt by 30 days rather than revoking tx1's active period
    const spyRefund = spyOn(xenditGateway, "createRefund").mockResolvedValueOnce({
      id: `rfd_sub2_${runSuffix}`,
      amount: 100000,
      status: "COMPLETED",
    });
    try {
      const op = await requestRefund(tx2Id, "Batal perpanjangan");
      createdOpIds.push(op.id);
      expect(op.status).toBe("COMPLETED");

      const licAfter = await db.query.licenses.findFirst({
        where: eq(licenses.licenseKey, initialKey),
      });
      expect(licAfter?.status).toBe("ACTIVE");
      expect(licAfter?.transactionId).toBe(tx1Id);
    } finally {
      spyRefund.mockRestore();
    }
  });

  it("enforces min_payout_threshold and payout_hold_days on handleDisburse", async () => {
    const smallTxId = `tx_small_${runSuffix}`;
    await db.insert(transactions).values({
      id: smallTxId,
      appId: liveApp.id,
      builderId: builder.id,
      mode: "live",
      paymentProvider: "xendit",
      xenditExternalId: `ext_${smallTxId}`,
      customerEmail: `small_${runSuffix}@test.invalid`,
      grossAmount: 20000,
      platformFee: 1000,
      netAmount: 19000,
      paymentStatus: "PAID",
      disbursementStatus: "PENDING",
    });

    const setSmall: any = {};
    const resSmall: any = await handleDisburse({
      params: { transactionId: smallTxId },
      set: setSmall,
      request: { headers: new Headers({ cookie: authCookie }) },
    });
    expect(setSmall.status).toBe(400);
    expect(resSmall.error).toContain("batas minimum");

    // Set payout_hold_days = 7 and test a large fresh transaction
    await db
      .insert(platformSettings)
      .values({ key: "payout_hold_days", value: "7", updatedAt: new Date() })
      .onConflictDoUpdate({
        target: platformSettings.key,
        set: { value: "7", updatedAt: new Date() },
      });

    const heldTxId = `tx_held_${runSuffix}`;
    await db.insert(transactions).values({
      id: heldTxId,
      appId: liveApp.id,
      builderId: builder.id,
      mode: "live",
      paymentProvider: "xendit",
      xenditExternalId: `ext_${heldTxId}`,
      customerEmail: `held_${runSuffix}@test.invalid`,
      grossAmount: 200000,
      platformFee: 10000,
      netAmount: 190000,
      paymentStatus: "PAID",
      disbursementStatus: "PENDING",
      paidAt: new Date(),
    });

    const setHeld: any = {};
    const resHeld: any = await handleDisburse({
      params: { transactionId: heldTxId },
      set: setHeld,
      request: { headers: new Headers({ cookie: authCookie }) },
    });
    expect(setHeld.status).toBe(400);
    expect(resHeld.error).toContain("masa tahan settlement");

    await db
      .update(platformSettings)
      .set({ value: "0", updatedAt: new Date() })
      .where(eq(platformSettings.key, "payout_hold_days"));
  });

  it("supports post-payout refund clawback and offsets it from the next payout", async () => {
    const oldPaidTxId = `tx_claw_${runSuffix}`;
    await db.insert(transactions).values({
      id: oldPaidTxId,
      appId: liveApp.id,
      builderId: builder.id,
      mode: "live",
      paymentProvider: "xendit",
      providerReferenceId: `pr-${oldPaidTxId}`,
      xenditExternalId: `ext_${oldPaidTxId}`,
      customerEmail: `claw_${runSuffix}@test.invalid`,
      grossAmount: 100000,
      platformFee: 5000,
      netAmount: 95000,
      paymentStatus: "PAID",
      disbursementStatus: "COMPLETED",
    });

    const spyRefund = spyOn(xenditGateway, "createRefund").mockResolvedValueOnce({
      id: `rfd_claw_${runSuffix}`,
      amount: 100000,
      status: "COMPLETED",
    });
    try {
      const op = await requestRefund(oldPaidTxId, "Garansi 7 hari pasca payout");
      createdOpIds.push(op.id);
      expect(op.status).toBe("COMPLETED");
    } finally {
      spyRefund.mockRestore();
    }

    const clawEntry = await db.query.morLedgerEntries.findFirst({
      where: and(
        eq(morLedgerEntries.builderId, builder.id),
        eq(morLedgerEntries.transactionId, oldPaidTxId),
        eq(morLedgerEntries.entryType, "REFUND_CLAWBACK")
      ),
    });
    expect(clawEntry?.amount).toBe(-95000);

    // Next live transaction of 200,000 (net 190,000) should disburse 190,000 - 95,000 = 95,000!
    const nextTxId = `tx_next_${runSuffix}`;
    await db.insert(transactions).values({
      id: nextTxId,
      appId: liveApp.id,
      builderId: builder.id,
      mode: "live",
      paymentProvider: "xendit",
      providerReferenceId: `pr-${nextTxId}`,
      xenditExternalId: `ext_${nextTxId}`,
      customerEmail: `next_${runSuffix}@test.invalid`,
      grossAmount: 200000,
      platformFee: 10000,
      netAmount: 190000,
      paymentStatus: "PAID",
      disbursementStatus: "PENDING",
    });

    const spyDisb = spyOn(xenditGateway, "createDisbursement").mockImplementation(async (p) => ({
      id: `disb_net_${runSuffix}`,
      externalId: p.externalId,
      amount: p.amount,
      bankCode: p.bankCode,
      accountHolderName: p.accountHolderName,
      status: "COMPLETED",
    }));

    try {
      const res = await submitPayout({
        transactionIds: [nextTxId],
        builderId: builder.id,
        gateway: xenditGateway,
        recipient: { bankCode: "BCA", accountNumber: "1234567890", accountHolderName: "Builder" },
        description: "Net after clawback",
      });
      createdOpIds.push(res.externalId);
      // 190.000 grossNet - 95.000 debtOffset = 95.000 - 7.215 Xendit payout fee = 87.785
      expect(res.amount).toBe(87785);
      expect(res.status).toBe("COMPLETED");
    } finally {
      spyDisb.mockRestore();
    }
  });

  it("handles Xendit dispute/chargeback webhook and excludes sandbox transactions from builder live totals", async () => {
    const dispTxId = `tx_disp_${runSuffix}`;
    const dispExtId = `ext_${dispTxId}`;
    await db.insert(transactions).values({
      id: dispTxId,
      appId: liveApp.id,
      builderId: builder.id,
      mode: "live",
      paymentProvider: "xendit",
      xenditExternalId: dispExtId,
      customerEmail: `disp_${runSuffix}@test.invalid`,
      grossAmount: 120000,
      platformFee: 6000,
      netAmount: 114000,
      paymentStatus: "PENDING",
      disbursementStatus: "PENDING",
    });
    const f = await fulfillPaymentTransaction({ id: dispTxId, appId: liveApp.id }, "CARD");
    expect(f.licenseKey).toBeTruthy();

    // Mark disbursement COMPLETED to verify dispute clawback too
    await db
      .update(transactions)
      .set({ disbursementStatus: "COMPLETED" })
      .where(eq(transactions.id, dispTxId));

    const verify = spyOn(XenditService, "verifyWebhook").mockResolvedValueOnce(true);
    try {
      const whRes = await handleXenditInvoiceWebhook({
        request: new Request("http://localhost/webhook/xendit"),
        headers: { "x-callback-token": "test" },
        body: { external_id: dispExtId, status: "DISPUTED" },
        set: {},
      });
      expect(whRes.status).toBe("DISPUTED");
    } finally {
      verify.mockRestore();
    }

    const updatedTx = await db.query.transactions.findFirst({
      where: eq(transactions.id, dispTxId),
    });
    expect(updatedTx?.paymentStatus).toBe("DISPUTED");

    const revokedLic = await db.query.licenses.findFirst({
      where: eq(licenses.licenseKey, f.licenseKey!),
    });
    expect(revokedLic?.status).toBe("REVOKED");

    // Sandbox transaction must not appear in live builder GMV
    await db.insert(transactions).values({
      id: `tx_sb_isolated_${runSuffix}`,
      appId: sandboxApp.id,
      builderId: builder.id,
      mode: "sandbox",
      paymentProvider: "sandbox",
      xenditExternalId: `ext_sb_${runSuffix}`,
      customerEmail: `sb_${runSuffix}@test.invalid`,
      grossAmount: 9999000,
      platformFee: 499950,
      netAmount: 9499050,
      paymentStatus: "PAID",
      disbursementStatus: "PENDING",
    });

    const panelBuilders = await handlePanelBuilders();
    const target = panelBuilders.builders.find((b) => b.id === builder.id);
    expect(target).toBeDefined();
    expect(target!.totalGMV).toBeLessThan(9999000);
  });
});
