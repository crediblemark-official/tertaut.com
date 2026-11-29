import { db } from "../../db";
import { transactions, apps, licenses } from "../../db/schema";
import { eq, or } from "drizzle-orm";
import { enforceRateLimitAsync } from "../../services/security/rateLimiter";
import { verifyPollTicket } from "../../utils/pollTicket";
import { buildPublicDeliveryPayload } from "../../utils/payment";
import { fulfillPaymentTransaction, markPendingTransactionTerminal } from "../webhook/fulfill";
import { WebhookService } from "../../services/notifications/webhooks";

export interface SimulateSandboxContext {
  body?: {
    transactionId?: string;
    txId?: string;
    ticket?: string;
    scenario?: string;
    failureReason?: string;
    [key: string]: any;
  };
  request?: Request | any;
  set?: { status?: number | string; [key: string]: any };
  [key: string]: any;
}

/**
 * Handler Simulasi Pembayaran Sandbox Tertaut (Testing & UAT).
 *
 * GUARD KEAMANAN KETAT:
 * 1. Menolak jika rate limit terlampaui.
 * 2. Menolak jika tiket otentikasi checkout tidak valid.
 * 3. MENOLAK KERAS jika transaksi atau aplikasi bukan ber-mode "sandbox".
 *    Transaksi LIVE tidak akan pernah bisa dilunasi melalui handler ini.
 */
export async function handleSimulateSandboxPayment({
  body,
  request,
  set = {},
}: SimulateSandboxContext) {
  const rl = await enforceRateLimitAsync(request, "checkout:simulate", 30, 60_000);
  if (!rl.allowed) {
    set.status = 429;
    return { error: "Terlalu banyak permintaan simulasi. Coba lagi sebentar lagi." };
  }

  const { transactionId, ticket } = body || {};
  if (!transactionId) {
    set.status = 400;
    return { error: "transactionId wajib disertakan" };
  }

  const tx = await db.query.transactions.findFirst({
    where: or(eq(transactions.id, transactionId), eq(transactions.xenditExternalId, transactionId)),
  });

  if (!tx) {
    set.status = 404;
    return { error: "Transaksi tidak ditemukan" };
  }

  if (!ticket || !verifyPollTicket(tx.id, ticket)) {
    set.status = 403;
    return { error: "Ticket autentikasi checkout tidak valid" };
  }

  const app = await db.query.apps.findFirst({
    where: eq(apps.id, tx.appId),
  });

  const isSandbox = app?.mode === "sandbox" && tx.mode === "sandbox";

  // HARD GUARD: Dilarang keras mensimulasikan transaksi LIVE
  if (!isSandbox) {
    set.status = 400;
    return {
      error: "Simulasi pembayaran hanya diizinkan untuk produk dalam mode Sandbox (Non-Live).",
      errorCode: "SANDBOX_ONLY_OPERATION",
    };
  }

  if (tx.paymentStatus === "PAID") {
    const lic = await db.query.licenses.findFirst({
      where: tx.licenseId ? eq(licenses.id, tx.licenseId) : eq(licenses.transactionId, tx.id),
    });
    const apiKey =
      lic?.apiKey || ((tx.metadata as Record<string, any> | null)?.apiKey as string | undefined);
    return {
      success: true,
      paymentStatus: "PAID",
      licenseKey: lic?.licenseKey || null,
      delivery: buildPublicDeliveryPayload(app, undefined, apiKey),
      message: "Transaksi sudah lunas sebelumnya",
    };
  }

  const normalizedScenario = String(body?.scenario || "PAID")
    .trim()
    .toUpperCase();
  if (
    normalizedScenario !== "PAID" &&
    normalizedScenario !== "FAILED" &&
    normalizedScenario !== "EXPIRED"
  ) {
    set.status = 400;
    return {
      success: false,
      error: "Skenario simulasi tidak valid. Gunakan PAID, FAILED, atau EXPIRED.",
    };
  }

  if (tx.paymentStatus === normalizedScenario) {
    return {
      success: true,
      paymentStatus: tx.paymentStatus,
      message: `Transaksi sudah berstatus ${tx.paymentStatus}.`,
    };
  }

  if (tx.paymentStatus !== "PENDING") {
    set.status = 409;
    return {
      success: false,
      error: `Transaksi sudah berstatus ${tx.paymentStatus} dan tidak dapat diubah ke ${normalizedScenario}.`,
      paymentStatus: tx.paymentStatus,
    };
  }

  if (normalizedScenario === "FAILED" || normalizedScenario === "EXPIRED") {
    const targetStatus = normalizedScenario as "FAILED" | "EXPIRED";
    const failureReason =
      body?.failureReason?.trim() ||
      (targetStatus === "EXPIRED" ? "PAYMENT_EXPIRED" : "SIMULATED_FAILURE");

    const transitioned = await markPendingTransactionTerminal(tx.id, targetStatus);
    if (transitioned) {
      await WebhookService.emitPayment("payment.failed", {
        eventId: `payment.failed:${tx.id}`,
        transaction: { ...tx, paymentStatus: targetStatus },
        app,
        payload: { failureReason },
      });
    }

    return {
      success: true,
      paymentStatus: targetStatus,
      failureReason,
      message:
        targetStatus === "EXPIRED"
          ? "Pembayaran sandbox disimulasikan kedaluwarsa (EXPIRED)."
          : "Pembayaran sandbox disimulasikan gagal (FAILED).",
    };
  }

  await fulfillPaymentTransaction(tx, tx.paymentChannel || "VA_BCA");

  const updatedTx = await db.query.transactions.findFirst({ where: eq(transactions.id, tx.id) });
  const lic = await db.query.licenses.findFirst({
    where: updatedTx?.licenseId
      ? eq(licenses.id, updatedTx.licenseId)
      : eq(licenses.transactionId, tx.id),
  });
  const apiKey =
    lic?.apiKey ||
    ((updatedTx?.metadata as Record<string, any> | null)?.apiKey as string | undefined);

  return {
    success: true,
    paymentStatus: "PAID",
    licenseKey: lic?.licenseKey || null,
    delivery: buildPublicDeliveryPayload(app, undefined, apiKey),
    message: "Pembayaran sandbox berhasil diselesaikan (Simulasi Lunas)",
  };
}
