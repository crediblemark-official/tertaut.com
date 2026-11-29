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
import {
  calculateMor,
  estimateGatewayFee,
  estimateXenditPayoutFee,
  resolveMinPayableForRail,
} from "../../utils/payment";
import { xenditGateway } from "../../services/payments/gateways/xenditGateway";
import { submitPayout } from "../../services/payments/payouts";

setupTestAuth();

describe("MoR Anti-Boncos: Builder Menanggung Biaya Xendit, Tertaut Ambil 5% Bersih", () => {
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

  it("Menghitung tarif resmi Xendit Indonesia (Payment Method + Rp 4.000 Processing + PPN 11%) & Payout Fee", () => {
    // QRIS 50.000 = (350 + 4.000) * 1.11 = 4.829
    expect(estimateGatewayFee(50_000, "QRIS", 4_000)).toBe(4829);
    // VA / Retail = (9.000 + 4.000) * 1.11 = 14.430
    expect(estimateGatewayFee(50_000, "VA_BCA", 4_000)).toBe(14430);
    expect(estimateGatewayFee(50_000, "ALFAMART", 4_000)).toBe(14430);
    // Payout 100.000 = (max(2.500, 1.000) + 4.000) * 1.11 = 7.215
    expect(estimateXenditPayoutFee(100_000, 4_000)).toBe(7215);
    // Payout 500.000 = (5.000 + 4.000) * 1.11 = 9.990
    expect(estimateXenditPayoutFee(500_000, 4_000)).toBe(9990);

    // calculateMor dengan gatewayFeeIdr dipotong dari builder: Tertaut ambil 5% bersih (2.500), builder dapat 50.000 - 2.500 - 14.430 = 33.070
    expect(calculateMor(50_000, 5, 0, 14_430)).toEqual({
      grossAmount: 50_000,
      platformFee: 2_500,
      netAmount: 33_070,
    });

    // Minimum VA agar net builder > 0: > 14.430 / 0.95 -> ~Rp 17.000
    expect(resolveMinPayableForRail("va", 5, 0, 4_000, 15_000, true)).toBe(17_000);
  });

  it("Checkout live memotong biaya Xendit dari netAmount builder dan Tertaut tetap mengambil 5%", async () => {
    // 1. Nominal Rp 10.000 -> ditolak AMOUNT_BELOW_MINIMUM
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

    // 2. VA pada Rp 15.000 (5% = 750 + VA 14.430 = 15.180 > 15.000) -> net builder <= 0 -> CHANNEL_NOT_ECONOMICAL
    const vaLowRes = await app.handle(
      new Request("http://localhost:8081/api/v1/checkout/session", {
        method: "POST",
        headers: {
          "content-type": "application/json",
          authorization: `Bearer ${builder.secretApiKey}`,
        },
        body: JSON.stringify({
          appId: liveApp.id,
          amount: 15_000,
          customerEmail: `va_too_low_${runSuffix}@buyer.invalid`,
          paymentRail: "va",
          vaBank: "BCA",
        }),
      })
    );
    expect(vaLowRes.status).toBe(400);
    const vaLowJson: any = await vaLowRes.json();
    expect(vaLowJson.errorCode).toBe("CHANNEL_NOT_ECONOMICAL");

    // 3. VA pada Rp 50.000 -> Tertaut ambil 5% (2.500), biaya Xendit VA (14.430) ditanggung builder -> netAmount = 33.070
    const vaSpy = spyOn(xenditGateway, "createOrder").mockResolvedValueOnce({
      orderId: `xnd_va_ok_${runSuffix}`,
      checkoutUrl: "https://checkout.xendit.co/mock",
      paymentRail: "va",
      vaBank: "BCA",
      paymentCode: "3901000001",
    });
    const vaRes = await app.handle(
      new Request("http://localhost:8081/api/v1/checkout/session", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({
          appId: liveApp.id,
          customerEmail: `va_ok_${runSuffix}@buyer.invalid`,
          paymentRail: "va",
          vaBank: "BCA",
        }),
      })
    );
    vaSpy.mockRestore();
    expect(vaRes.status).toBe(200);
    const vaJson: any = await vaRes.json();
    expect(vaJson.platformFee).toBe(2_500);
    expect(vaJson.netDisbursementAmount).toBe(33_070);

    const tx = await db.query.transactions.findFirst({
      where: eq(transactions.id, vaJson.transactionId),
    });
    expect(tx?.platformFee).toBe(2_500);
    expect(tx?.estimatedGatewayFee).toBe(14_430);
    expect(tx?.netAmount).toBe(33_070);
  });

  it("Payout otomatis memotong biaya transfer Xendit (1% min Rp 2.500 + Rp 4.000 + PPN 11%) dari pencairan builder", async () => {
    const txId = `tx_pf_xnd_${runSuffix}`;
    await db.insert(transactions).values({
      id: txId,
      appId: liveApp.id,
      builderId: builder.id,
      mode: "live",
      paymentProvider: "xendit",
      xenditExternalId: `tt_pf_x_${runSuffix}`,
      customerEmail: "pf@buyer.invalid",
      grossAmount: 110_000,
      platformFee: 5_500,
      estimatedGatewayFee: 4_500,
      netAmount: 100_000,
      paymentStatus: "PAID",
      disbursementStatus: "PENDING",
      paidAt: new Date(Date.now() - 86_400_000),
    });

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
      const payout = await submitPayout({
        transactionIds: [txId],
        builderId: builder.id,
        gateway: xenditGateway,
        recipient: {
          bankCode: "BCA",
          accountNumber: "1234567890",
          accountHolderName: builder.name,
        },
        description: "Payout builder pays Xendit fee",
      });
      // netAmount 100.000 - Xendit payout fee 7.215 = 92.785
      expect(payout.amount).toBe(92_785);
    } finally {
      spy.mockRestore();
    }
  });
});
