import { applyPayoutCallback } from "../../services/payments/payouts";
import { recordLedgerEntry } from "../../services/payments/mor";
import { LicenseTokenService } from "../../services/licensing/licenseToken";
import { WebhookService } from "../../services/notifications/webhooks";
import { db } from "../../db";
import { transactions, licenses, revokedTokens, licenseEvents } from "../../db/schema";
import { eq, and, inArray, or, isNull } from "drizzle-orm";
import { XenditService } from "../../services/payments/xendit";
import { enforceRateLimitAsync } from "../../services/security/rateLimiter";
import { fulfillPaymentTransaction, markPendingTransactionTerminal } from "./fulfill";
import type { WebhookContext, WebhookHeaderContext } from "./types";

/**
 * Handler untuk Xendit Invoice webhook (Idempotent & Secured via x-callback-token)
 */
export async function handleXenditInvoiceWebhook({ request, headers, body, set }: WebhookContext) {
  const rl = await enforceRateLimitAsync(request, "webhook:xendit", 120, 60_000);
  if (!rl.allowed) {
    set.status = 429;
    return { error: "Too many webhook requests" };
  }

  const callbackToken =
    headers["x-callback-token"] ||
    headers["X-CALLBACK-TOKEN"] ||
    headers["x-callback-token-header"];

  const isValidToken = await XenditService.verifyWebhook(callbackToken);
  if (!isValidToken) {
    set.status = 401;
    return { error: "Invalid callback verification token" };
  }

  // Ekstraksi multi-format (Invoice v2, Payments API v3, Virtual Account, & QRIS callbacks)
  const data = body?.data || {};
  const externalId =
    body?.external_id ||
    body?.externalId ||
    data?.reference_id ||
    data?.external_id ||
    data?.referenceId;

  const xenditInvoiceId =
    body?.id ||
    data?.payment_id ||
    data?.payment_request_id ||
    data?.id ||
    body?.payment_id ||
    body?.callback_virtual_account_id;

  const rawStatus =
    body?.status ||
    data?.status ||
    (body?.event === "payment.capture" ||
    body?.event === "payment.succeeded" ||
    body?.event === "payment_request.succeeded"
      ? "PAID"
      : body?.event === "payment_request.expiry"
        ? "EXPIRED"
        : body?.event === "payment_request.failed" || body?.event === "payment.failed"
          ? "FAILED"
          : body?.callback_virtual_account_id && body?.payment_id && Number(body?.amount) > 0
            ? "PAID"
            : undefined);

  const payment_channel =
    body?.payment_channel ||
    body?.paymentChannel ||
    data?.channel_code ||
    data?.payment_method?.virtual_account?.channel_code ||
    data?.payment_method?.over_the_counter?.channel_code ||
    data?.payment_method?.ewallet?.channel_code ||
    data?.payment_method?.qr_code?.channel_code ||
    data?.payment_method?.type ||
    body?.bank_code;

  const payment_method =
    body?.payment_method ||
    body?.paymentMethod ||
    data?.payment_method?.virtual_account?.channel_code ||
    data?.payment_method?.over_the_counter?.channel_code ||
    data?.payment_method?.ewallet?.channel_code ||
    data?.payment_method?.qr_code?.channel_code ||
    data?.payment_method?.type ||
    body?.payment_channel;

  if (!externalId && !xenditInvoiceId) {
    // Tangani event ping / tes koneksi umum dari Xendit
    if (body?.event || body?.type || body?.business_id) {
      return {
        received: true,
        acknowledged: true,
        message: "Xendit event received successfully",
      };
    }
    set.status = 400;
    return { error: "Missing external_id or id" };
  }

  // Lookup transaksi via externalId atau invoiceId
  let tx = externalId
    ? await db.query.transactions.findFirst({
        where: eq(transactions.xenditExternalId, externalId),
      })
    : null;

  if (!tx && xenditInvoiceId) {
    tx = await db.query.transactions.findFirst({
      where: eq(transactions.xenditInvoiceId, xenditInvoiceId),
    });
  }

  if (!tx) {
    const isTestSample =
      externalId?.startsWith("demo_") ||
      externalId?.startsWith("sample_") ||
      externalId?.startsWith("test_") ||
      externalId === "demo_123456789";

    console.warn(
      `[XenditWebhook] Transaksi tidak ditemukan untuk external_id: ${externalId}, invoice_id: ${xenditInvoiceId}`
    );

    return {
      received: true,
      acknowledged: true,
      message: isTestSample
        ? "Test webhook acknowledged successfully"
        : "Webhook received but transaction was not found in database",
    };
  }

  const normalizedStatus = String(rawStatus || "").toUpperCase();

  if (
    normalizedStatus === "PAID" ||
    normalizedStatus === "SETTLED" ||
    normalizedStatus === "SUCCEEDED" ||
    normalizedStatus === "COMPLETED"
  ) {
    // Verifikasi nominal pembayaran untuk mencegah pemalsuan/underpayment (BUG-4)
    const rawAmountValue =
      body?.paid_amount ??
      body?.amount ??
      data?.amount ??
      data?.capture_amount ??
      data?.request_amount;
    const amountPresent = rawAmountValue !== undefined;
    const paidAmount = Number.isFinite(Number(rawAmountValue))
      ? Math.round(Number(rawAmountValue))
      : NaN;

    if (
      tx.paymentStatus === "PENDING" &&
      amountPresent &&
      (!Number.isFinite(paidAmount) || paidAmount !== tx.grossAmount)
    ) {
      console.warn(
        `[XenditWebhook] Amount mismatch: received=${paidAmount} vs expected=${tx.grossAmount} (tx: ${tx.id}, external_id: ${externalId}) — callback ditolak demi keamanan.`
      );
      return {
        success: false,
        status: "error",
        message: "AMOUNT_MISMATCH",
        transactionId: tx.id,
        expected: tx.grossAmount,
        received: paidAmount,
      };
    }

    const channel = payment_method || payment_channel || "XENDIT";
    const result = await fulfillPaymentTransaction(tx, channel);
    return { success: result.status === "success", ...result };
  }

  // EXPIRED/FAILED/CANCELED/VOIDED adalah status terminal: revoke lisensi & rollback kupon secara atomik hanya dari PENDING.
  const terminalStatus =
    normalizedStatus === "EXPIRED"
      ? "EXPIRED"
      : normalizedStatus === "FAILED" ||
          normalizedStatus === "CANCELED" ||
          normalizedStatus === "CANCELLED" ||
          normalizedStatus === "VOIDED"
        ? "FAILED"
        : null;

  if (terminalStatus) {
    await markPendingTransactionTerminal(tx.id, terminalStatus);
  }

  // Tangani event dispute / chargeback pasca-pembayaran
  const isDisputeEvent =
    normalizedStatus === "DISPUTED" ||
    normalizedStatus === "CHARGEBACK" ||
    body?.event === "payment.dispute" ||
    body?.event === "dispute.created" ||
    body?.event === "chargeback.created";

  if (isDisputeEvent && tx.paymentStatus === "PAID") {
    await db.transaction(async (trx) => {
      const [locked] = await trx
        .select()
        .from(transactions)
        .where(eq(transactions.id, tx.id))
        .for("update");
      if (!locked || locked.paymentStatus !== "PAID") return;

      await trx
        .update(transactions)
        .set({
          paymentStatus: "DISPUTED",
          ...(locked.disbursementStatus === "PENDING"
            ? { disbursementStatus: "CANCELLED" as const }
            : {}),
          updatedAt: new Date(),
        })
        .where(eq(transactions.id, locked.id));

      if (locked.disbursementStatus === "COMPLETED" && locked.netAmount > 0) {
        await recordLedgerEntry(
          {
            builderId: locked.builderId,
            transactionId: locked.id,
            mode: locked.mode,
            entryType: "DISPUTE_CLAWBACK",
            amount: -locked.netAmount,
            idempotencyKey: `dispute_clawback:${locked.id}`,
            note: `Clawback chargeback/dispute Xendit untuk transaksi ${locked.id}`,
          },
          trx
        );
      }

      const [license] = await trx
        .select()
        .from(licenses)
        .where(
          locked.licenseId
            ? eq(licenses.id, locked.licenseId)
            : eq(licenses.transactionId, locked.id)
        )
        .for("update");

      if (license && license.status !== "REVOKED") {
        await trx
          .update(licenses)
          .set({ status: "REVOKED", updatedAt: new Date() })
          .where(eq(licenses.id, license.id));

        if (license.offlineJwtGraceToken) {
          const decoded = await LicenseTokenService.verify(license.offlineJwtGraceToken);
          if (decoded.valid && decoded.claims) {
            await trx
              .insert(revokedTokens)
              .values({
                jti: decoded.claims.jti,
                licenseId: license.id,
                licenseKey: license.licenseKey,
                reason: "DISPUTE_CHARGEBACK",
                expiresAt: new Date(decoded.claims.exp * 1000),
              })
              .onConflictDoNothing();
          }
        }

        await trx.insert(licenseEvents).values({
          id: `evt_${crypto.randomUUID()}`,
          licenseId: license.id,
          appId: license.appId,
          licenseKey: license.licenseKey,
          actorType: "SYSTEM",
          event: "license.revoked",
          payload: { transactionId: locked.id, reason: "DISPUTE_CHARGEBACK" },
        });

        await WebhookService.emit(
          "license.revoked",
          {
            license: { ...license, status: "REVOKED" },
            actorType: "SYSTEM",
            payload: { reason: "DISPUTE_CHARGEBACK", transactionId: locked.id },
          },
          trx
        );
      }
    });

    return { received: true, status: "DISPUTED" };
  }

  return { received: true, status: terminalStatus || normalizedStatus };
}

export async function handleXenditDisbursementWebhook({
  headers,
  body,
  set,
}: WebhookHeaderContext) {
  const callbackToken =
    headers["x-callback-token"] ||
    headers["X-CALLBACK-TOKEN"] ||
    headers["x-callback-token-header"];

  const isValidToken = await XenditService.verifyWebhook(callbackToken);
  if (!isValidToken) {
    set.status = 401;
    return { error: "Invalid callback verification token" };
  }

  const data = body?.data || body || {};
  const id = data.id;
  const externalId = data.reference_id || data.referenceId || data.external_id;
  const status = data.status;

  if (!id && !externalId) {
    set.status = 400;
    return { error: "Missing disbursement id or external_id" };
  }

  const identities = [];
  if (id) identities.push(eq(transactions.disbursementId, id));
  if (externalId) {
    identities.push(eq(transactions.disbursementExternalId, externalId));
    // Compatibility for payouts created before separate provider/reference fields.
    identities.push(eq(transactions.disbursementId, externalId));
  }

  await applyPayoutCallback("xendit", externalId, id, status);
  const normalized = String(status || "").toUpperCase();
  const nextStatus =
    normalized === "COMPLETED" || normalized === "SUCCEEDED"
      ? "COMPLETED"
      : normalized === "FAILED" || normalized === "REVERSED" || normalized === "CANCELLED"
        ? "FAILED"
        : null;

  if (nextStatus) {
    await db
      .update(transactions)
      .set({ disbursementStatus: nextStatus as any, updatedAt: new Date() })
      .where(
        and(
          or(...identities),
          isNull(transactions.payoutOperationId),
          inArray(transactions.disbursementStatus, ["PROCESSING", "PENDING"])
        )
      );
  }

  return { received: true, status: normalized };
}
