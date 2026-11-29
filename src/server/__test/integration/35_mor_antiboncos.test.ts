import { describe, it, expect, beforeAll, afterAll, spyOn } from "bun:test";
import { setupTestAuth } from "../setup";
import { app } from "../../index";
import { db } from "../../db";
import {
  apps,
  builders,
  coupons,
  morLedgerEntries,
  paymentOperations,
  platformSettings,
  transactions,
} from "../../db/schema";
import { eq } from "drizzle-orm";
import { randomBytes } from "crypto";
import { calculateMor, estimateGatewayFee, resolveMinPayableForRail } from "../../utils/payment";
import { xenditGateway } from "../../services/payments/gateways/xenditGateway";
import { submitPayout } from "../../services/payments/payouts";

setupTestAuth();

describe("MoR Anti-Boncos: Xendit Fee Floors, Hybrid Fee & Payout Fee", () => {
  const runSuffix = randomBytes(4).toString("hex");
  let builder: typeof builders.$inferSelect;
  let liveApp: typeof apps.$inferSelect;
  let smallPriceApp: typeof apps.$inferSelect;
  let coupon: typeof coupons.$inferSelect;
  const createdOpIds: string[] = [];

  beforeAll(async () => {
    const [b] = await db
      .insert(builders)
      .values({
        name: `AntiBoncos Builder ${runSuffix}`,
        email: `antiboncos_${runSuffix}@test.invalid`,
        apiKey: `tt_live_ab_${runSuffix}`,
        secretApiKey: `tt_secret_ab_${runSuffix}`,
        disbursementAccount: {
          bankCode: "BCA",
          accountNumber: "1234567890",
          accountHolderName: `AntiBoncos Builder ${runSuffix}`,
        },
      })
      .returning();
    builder = b;

    const [createdLive] = await db
      .insert(apps)
      .values({
        id: `app_ab_live_${runSuffix}`,
        builderId: builder.id,
        apiKey: `tt_live_app_ab_${runSuffix}`,
        name: `AntiBoncos Live ${runSuffix}`,
        slug: `antiboncos-live-${runSuffix}`,
        mode: "live",
        targetPrice: 50_000,
      })
      .returning();
    liveApp = createdLive;

    const [createdSmall] = await db
      .insert(apps)
      .values({
        id: `app_ab_small_${runSuffix}`,
        builderId: builder.id,
        apiKey: `tt_live_app_small_${runSuffix}`,
        name: `AntiBoncos Small ${runSuffix}`,
        slug: `antiboncos-small-${runSuffix}`,
        mode: "live",
        targetPrice: 10_000,
      })
      .returning();
    smallPriceApp = createdSmall;

    const [c] = await db
      .insert(coupons)
      .values({
        id: `cpn_ab_${runSuffix}`,
        appId: liveApp.id,
        code: `AB50_${runSuffix.toUpperCase()}`,
        discountPercent: 50,
        maxRedemptions: 5,
        redemptionCount: 0,
        isActive: true,
      })
      .returning();
    coupon = c;
  });

  afterAll(async () => {
    await db
      .update(platformSettings)
      .set({ value: "0", updatedAt: new Date() })
      .where(eq(platformSettings.key, "platform_fixed_fee_idr"));
    await db
      .update(platformSettings)
      .set({ value: "0", updatedAt: new Date() })
      .where(eq(platformSettings.key, "payout_fee_idr"));
    await db.delete(morLedgerEntries).where(eq(morLedgerEntries.builderId, builder.id));
    await db.delete(transactions).where(eq(transactions.builderId, builder.id));
    for (const opId of createdOpIds) {
      await db.delete(paymentOperations).where(eq(paymentOperations.id, opId));
    }
    await db.delete(coupons).where(eq(coupons.appId, liveApp.id));
    await db.delete(apps).where(eq(apps.id, liveApp.id));
    await db.delete(apps).where(eq(apps.id, smallPriceApp.id));
    await db.delete(builders).where(eq(builders.id, builder.id));
  });

  it("Menghitung hybrid fee, estimasi processing fee Xendit, dan break-even per rail", () => {
    expect(calculateMor(50_000, 5, 4_500)).toEqual({
      grossAmount: 50_000,
      platformFee: 7_000,
      netAmount: 43_000,
    });
    expect(estimateGatewayFee(50_000, "QRIS", 4_000)).toBe(389 + 4440);
    expect(estimateGatewayFee(50_000, "VA_BCA", 0)).toBe(4440);

    // Pada 5% flat tanpa fixed fee, VA (Rp 4.440) butuh minimal > Rp 88.800 -> dibulatkan ke Rp 90.000
    expect(resolveMinPayableForRail("va", 5, 0, 0, 15_000)).toBe(90_000);
    // Dengan hybrid +4500 fixed fee, VA aman mulai dari minCheckout (Rp 15.000)
    expect(resolveMinPayableForRail("va", 5, 4_500, 0, 15_000)).toBe(15_000);
  });

  it("Menolak checkout live di bawah min_paid_checkout_amount (Rp 15.000) dan VA di bawah titik impas", async () => {
    // 1. Nominal Rp 10.000 -> AMOUNT_BELOW_MINIMUM
    const lowRes = await app.handle(
      new Request("http://localhost:8081/api/v1/checkout/session", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          appId: smallPriceApp.id,
          customerEmail: `low_${runSuffix}@buyer.invalid`,
          paymentRail: "qris",
        }),
      })
    );
    expect(lowRes.status).toBe(400);
    const lowJson: any = await lowRes.json();
    expect(lowJson.errorCode).toBe("AMOUNT_BELOW_MINIMUM");

    // 2. VA pada Rp 50.000 (fee 5% = Rp 2.500 < VA Rp 4.440) -> CHANNEL_NOT_ECONOMICAL, tanpa klaim kupon
    const vaSpy = spyOn(xenditGateway, "createOrder");
    const vaRes = await app.handle(
      new Request("http://localhost:8081/api/v1/checkout/session", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          appId: liveApp.id,
          customerEmail: `va_low_${runSuffix}@buyer.invalid`,
          paymentRail: "va",
          vaBank: "BCA",
          couponCode: coupon.code,
        }),
      })
    );
    expect(vaRes.status).toBe(400);
    const vaJson: any = await vaRes.json();
    expect(vaJson.errorCode).toBe("CHANNEL_NOT_ECONOMICAL");
    expect(vaSpy).not.toHaveBeenCalled();
    vaSpy.mockRestore();

    const couponAfter = await db.query.coupons.findFirst({ where: eq(coupons.id, coupon.id) });
    expect(couponAfter?.redemptionCount).toBe(0);

    // 3. QRIS pada Rp 50.000 (fee 5% = Rp 2.500 > QRIS Rp 389) -> diterima
    const qrisSpy = spyOn(xenditGateway, "createOrder").mockResolvedValueOnce({
      orderId: `xnd_qris_ok_${runSuffix}`,
      checkoutUrl: "https://checkout.xendit.co/mock",
      paymentRail: "qris",
      paymentCode: "00020101...",
    });
    const qrisRes = await app.handle(
      new Request("http://localhost:8081/api/v1/checkout/session", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          appId: liveApp.id,
          customerEmail: `qris_ok_${runSuffix}@buyer.invalid`,
          paymentRail: "qris",
        }),
      })
    );
    qrisSpy.mockRestore();
    expect(qrisRes.status).toBe(200);
  });

  it("Memotong payout_fee_idr untuk pencairan kecil dan membebaskannya di atas ambang waive", async () => {
    await db
      .insert(platformSettings)
      .values({ key: "payout_fee_idr", value: "3500", updatedAt: new Date() })
      .onConflictDoUpdate({
        target: platformSettings.key,
        set: { value: "3500", updatedAt: new Date() },
      });

    const txSmallId = `tx_pf_small_${runSuffix}`;
    const txLargeId = `tx_pf_large_${runSuffix}`;
    await db.insert(transactions).values([
      {
        id: txSmallId,
        appId: liveApp.id,
        builderId: builder.id,
        mode: "live",
        paymentProvider: "xendit",
        xenditExternalId: `tt_pf_s_${runSuffix}`,
        customerEmail: "s@buyer.invalid",
        grossAmount: 100_000,
        platformFee: 5_000,
        netAmount: 95_000,
        paymentStatus: "PAID",
        disbursementStatus: "PENDING",
        paidAt: new Date(Date.now() - 86_400_000),
      },
      {
        id: txLargeId,
        appId: liveApp.id,
        builderId: builder.id,
        mode: "live",
        paymentProvider: "xendit",
        xenditExternalId: `tt_pf_l_${runSuffix}`,
        customerEmail: "l@buyer.invalid",
        grossAmount: 600_000,
        platformFee: 30_000,
        netAmount: 570_000,
        paymentStatus: "PAID",
        disbursementStatus: "PENDING",
        paidAt: new Date(Date.now() - 86_400_000),
      },
    ]);

    const spy = spyOn(xenditGateway, "createDisbursement").mockImplementation(async (params) => {
      createdOpIds.push(params.externalId);
      return {
        id: `disb_${params.externalId}`,
        externalId: params.externalId,
        amount: params.amount,
        bankCode: params.bankCode,
        accountHolderName: params.accountHolderName,
        status: "COMPLETED",
      };
    });

    try {
      const smallPayout = await submitPayout({
        transactionIds: [txSmallId],
        builderId: builder.id,
        gateway: xenditGateway,
        recipient: {
          bankCode: "BCA",
          accountNumber: "1234567890",
          accountHolderName: builder.name,
        },
        description: "Small payout with fee",
      });
      // 95.000 - 3.500 = 91.500
      expect(smallPayout.amount).toBe(91_500);

      const largePayout = await submitPayout({
        transactionIds: [txLargeId],
        builderId: builder.id,
        gateway: xenditGateway,
        recipient: {
          bankCode: "BCA",
          accountNumber: "1234567890",
          accountHolderName: builder.name,
        },
        description: "Large payout waived fee",
      });
      // >= 500.000 -> gratis biaya payout -> 570.000 penuh
      expect(largePayout.amount).toBe(570_000);
    } finally {
      spy.mockRestore();
      await db
        .update(platformSettings)
        .set({ value: "0", updatedAt: new Date() })
        .where(eq(platformSettings.key, "payout_fee_idr"));
    }
  });
});
