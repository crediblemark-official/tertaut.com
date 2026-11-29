import { describe, it, expect, beforeAll, afterAll, spyOn } from "bun:test";
import { setupTestAuth } from "../setup";
import { app } from "../../index";
import { db } from "../../db";
import { apps, builders, morLedgerEntries, paymentOperations, transactions } from "../../db/schema";
import { eq } from "drizzle-orm";
import { randomBytes } from "crypto";
import {
  resolveDisbursementAccount,
  validateDisbursementAccountInput,
} from "../../services/payments/payoutAccount";
import { xenditGateway } from "../../services/payments/gateways/xenditGateway";
import { applyPayoutResult, submitPayout } from "../../services/payments/payouts";
import { runScheduledAutoPayout } from "../../tasks/scheduler";

setupTestAuth();

describe("Payout Account Validation (Opsi B), Failed Retry & Auto-Payout", () => {
  const runSuffix = randomBytes(4).toString("hex");
  let builder: typeof builders.$inferSelect;
  let liveApp: typeof apps.$inferSelect;
  const createdOpIds: string[] = [];

  beforeAll(async () => {
    const [b] = await db
      .insert(builders)
      .values({
        name: `Budi Santoso ${runSuffix}`,
        email: `payout_val_${runSuffix}@test.invalid`,
        apiKey: `tt_live_val_${runSuffix}`,
        secretApiKey: `tt_secret_val_${runSuffix}`,
        disbursementAccount: null,
      })
      .returning();
    builder = b;

    const [createdApp] = await db
      .insert(apps)
      .values({
        id: `app_payout_val_${runSuffix}`,
        builderId: builder.id,
        apiKey: `tt_live_app_val_${runSuffix}`,
        name: `Payout Val App ${runSuffix}`,
        slug: `payout-val-${runSuffix}`,
        mode: "live",
        targetPrice: 100_000,
      })
      .returning();
    liveApp = createdApp;
  });

  afterAll(async () => {
    await db.delete(morLedgerEntries).where(eq(morLedgerEntries.builderId, builder.id));
    await db.delete(transactions).where(eq(transactions.builderId, builder.id));
    for (const opId of createdOpIds) {
      await db.delete(paymentOperations).where(eq(paymentOperations.id, opId));
    }
    await db.delete(apps).where(eq(apps.id, liveApp.id));
    await db.delete(builders).where(eq(builders.id, builder.id));
  });

  it("Menolak rekening jika accountHolderName kosong, berbeda dari builder.name, atau digit bank salah", () => {
    const missingName = validateDisbursementAccountInput({
      bankCode: "BCA",
      accountNumber: "1234567890",
      accountHolderName: "",
      builderName: builder.name,
    });
    expect(missingName.ok).toBe(false);

    const mismatchName = validateDisbursementAccountInput({
      bankCode: "BCA",
      accountNumber: "1234567890",
      accountHolderName: "Nama Orang Lain",
      builderName: builder.name,
    });
    expect(mismatchName.ok).toBe(false);
    if (!mismatchName.ok) expect(mismatchName.error).toContain("harus sama dengan nama profil");

    const badDigits = validateDisbursementAccountInput({
      bankCode: "BCA",
      accountNumber: "12345",
      accountHolderName: builder.name,
      builderName: builder.name,
    });
    expect(badDigits.ok).toBe(false);
    if (!badDigits.ok) expect(badDigits.error).toContain("10 digit");

    const valid = validateDisbursementAccountInput({
      bankCode: "BCA",
      accountNumber: "1234567890",
      accountHolderName: `  ${builder.name.toUpperCase()}  `,
      builderName: builder.name,
    });
    expect(valid.ok).toBe(true);
  });

  it("resolveDisbursementAccount tidak lagi fallback ke nama dummy jika accountHolderName kosong atau tidak cocok", () => {
    expect(
      resolveDisbursementAccount({
        name: "Budi Santoso",
        disbursementAccount: { bankCode: "BCA", accountNumber: "1234567890" },
      })
    ).toBeNull();

    expect(
      resolveDisbursementAccount({
        name: "Budi Santoso",
        disbursementAccount: {
          bankCode: "BCA",
          accountNumber: "1234567890",
          accountHolderName: "Andi Wijaya",
        },
      })
    ).toBeNull();

    expect(
      resolveDisbursementAccount({
        name: "Budi Santoso",
        disbursementAccount: {
          bankCode: "BCA",
          accountNumber: "1234567890",
          accountHolderName: "budi santoso",
        },
      })
    ).toEqual({
      bankCode: "BCA",
      accountNumber: "1234567890",
      accountHolderName: "budi santoso",
    });
  });

  it("Payout FAILED mengembalikan kelayakan saldo untuk dicairkan ulang (retry) setelah rekening valid", async () => {
    const txId = `tx_retry_${runSuffix}`;
    await db.insert(transactions).values({
      id: txId,
      appId: liveApp.id,
      builderId: builder.id,
      mode: "live",
      paymentProvider: "xendit",
      xenditExternalId: `tt_retry_${runSuffix}`,
      customerEmail: "buyer@retry.invalid",
      grossAmount: 100_000,
      platformFee: 5_000,
      netAmount: 95_000,
      paymentStatus: "PAID",
      disbursementStatus: "PENDING",
      paidAt: new Date(Date.now() - 2 * 86_400_000),
    });

    // 1. Payout pertama berstatus PROCESSING lalu gagal (FAILED)
    const sendSpy = spyOn(xenditGateway, "createDisbursement").mockImplementationOnce(
      async (p) => ({
        id: `disb_fail_${runSuffix}`,
        externalId: p.externalId,
        amount: p.amount,
        bankCode: p.bankCode,
        accountHolderName: builder.name,
        status: "PROCESSING",
      })
    );
    const first = await submitPayout({
      transactionIds: [txId],
      builderId: builder.id,
      gateway: xenditGateway,
      recipient: {
        bankCode: "BCA",
        accountNumber: "1234567890",
        accountHolderName: builder.name,
      },
      description: "First attempt",
    });
    sendSpy.mockRestore();
    createdOpIds.push(first.externalId);

    await applyPayoutResult(first.externalId, {
      id: first.id,
      amount: first.amount,
      status: "FAILED",
    });

    const afterFail = await db.query.transactions.findFirst({ where: eq(transactions.id, txId) });
    expect(afterFail?.disbursementStatus).toBe("FAILED");

    // 2. Retry payout transaksi berstatus FAILED berhasil dicairkan kembali
    const retrySpy = spyOn(xenditGateway, "createDisbursement").mockImplementationOnce(
      async (p) => ({
        id: `disb_ok_${runSuffix}`,
        externalId: p.externalId,
        amount: p.amount,
        bankCode: p.bankCode,
        accountHolderName: builder.name,
        status: "COMPLETED",
      })
    );
    const retried = await submitPayout({
      transactionIds: [txId],
      builderId: builder.id,
      gateway: xenditGateway,
      recipient: {
        bankCode: "BCA",
        accountNumber: "1234567890",
        accountHolderName: builder.name,
      },
      description: "Retry attempt",
    });
    retrySpy.mockRestore();
    createdOpIds.push(retried.externalId);

    expect(retried.status).toBe("COMPLETED");
    const afterRetry = await db.query.transactions.findFirst({ where: eq(transactions.id, txId) });
    expect(afterRetry?.disbursementStatus).toBe("COMPLETED");
  });

  it("runScheduledAutoPayout mencairkan saldo matang secara otomatis bagi builder yang rekeningnya cocok profil", async () => {
    await db
      .update(builders)
      .set({
        disbursementAccount: {
          bankCode: "BCA",
          accountNumber: "1234567890",
          accountHolderName: builder.name,
        },
      })
      .where(eq(builders.id, builder.id));

    const autoTxId = `tx_auto_${runSuffix}`;
    await db.insert(transactions).values({
      id: autoTxId,
      appId: liveApp.id,
      builderId: builder.id,
      mode: "live",
      paymentProvider: "xendit",
      xenditExternalId: `tt_auto_${runSuffix}`,
      customerEmail: "buyer@auto.invalid",
      grossAmount: 100_000,
      platformFee: 5_000,
      netAmount: 95_000,
      paymentStatus: "PAID",
      disbursementStatus: "PENDING",
      paidAt: new Date(Date.now() - 8 * 86_400_000),
    });

    const spy = spyOn(xenditGateway, "createDisbursement").mockImplementation(async (params) => {
      createdOpIds.push(params.externalId);
      return {
        id: `disb_auto_${Date.now()}`,
        externalId: params.externalId,
        amount: params.amount,
        bankCode: params.bankCode,
        accountHolderName: params.accountHolderName,
        status: "COMPLETED",
      };
    });

    try {
      const res = await runScheduledAutoPayout({ force: true });
      expect(res.skipped).toBe(false);
      expect((res.processedCount || 0) >= 1).toBe(true);

      const txAfter = await db.query.transactions.findFirst({
        where: eq(transactions.id, autoTxId),
      });
      expect(txAfter?.disbursementStatus).toBe("COMPLETED");
    } finally {
      spy.mockRestore();
    }
  });
});
