import { db } from "../../db";
import { transactions, licenses, apps } from "../../db/schema";
import { eq, and } from "drizzle-orm";
import { LicenseService } from "../../services/licensing/license";
import { EmailService } from "../../services/notifications/email";
import { WebhookService } from "../../services/notifications/webhooks";
import { AuditService } from "../../services/security/audit";
import { estimateGatewayFee, resolveAppGrantDays } from "../../utils/payment";
import { recordLedgerEntry } from "../../services/payments/mor";
import { randomBytes } from "crypto";

async function sendLicenseIssuedEmail(result: any): Promise<void> {
  if (!result?.appId || !result?.customerEmail) return;
  try {
    const app = await db.query.apps.findFirst({ where: eq(apps.id, result.appId) });
    const delivery = app?.deliveryConfig;
    const apiAccessConfig = delivery?.apiAccess?.enabled
      ? {
          ...delivery.apiAccess,
          apiKey: result.apiKey,
        }
      : undefined;

    const isLicenseKeyEnabled =
      delivery?.licenseKey?.enabled !== false && Boolean(result.licenseKey);
    const hasAnyDelivery = Boolean(
      isLicenseKeyEnabled ||
      delivery?.fileDownload?.enabled ||
      delivery?.privateNote?.enabled ||
      apiAccessConfig
    );
    if (!hasAnyDelivery) return;

    await EmailService.sendLicenseIssued({
      to: result.customerEmail,
      appName: app?.name || "Produk Digital",
      licenseKey: result.licenseKey || null,
      expiresAt: result.expiresAt,
      deliveryDetails: delivery
        ? {
            licenseKeyEnabled: isLicenseKeyEnabled,
            fileDownload: delivery.fileDownload?.enabled ? delivery.fileDownload : undefined,
            privateNote: delivery.privateNote?.enabled ? delivery.privateNote : undefined,
            apiAccess: apiAccessConfig,
          }
        : { licenseKeyEnabled: isLicenseKeyEnabled },
    });
  } catch (err: any) {
    // Pengiriman email tidak boleh menggagalkan fulfillment pembayaran.
    console.error("[Webhook] Gagal kirim email lisensi:", err?.message || err);
  }
}

/**
 * Fulfill payment dan terbitkan lisensi secara universal & idempotent
 */
export async function fulfillPaymentTransaction(tx: any, paymentChannel: string = "QRIS") {
  const now = new Date();

  try {
    const result = await db.transaction(async (trx) => {
      // Kunci baris transaksi agar callback paralel tidak diproses ganda.
      const [locked] = await trx
        .select()
        .from(transactions)
        .where(eq(transactions.id, tx.id))
        .for("update");

      if (!locked) {
        return { status: "error", message: "Transaction not found", transactionId: tx.id };
      }

      // NFR: Idempotensi Webhook (Cegah duplikasi saldo & lisensi jika callback dikirim berulang)
      if (locked.paymentStatus === "PAID") {
        return {
          status: "success",
          message: "Transaction already verified and processed (idempotent)",
          transactionId: tx.id,
        };
      }

      // Refunded or disputed transactions are terminal; delayed callbacks must not resurrect them.
      if (locked.paymentStatus === "REFUNDED" || locked.paymentStatus === "DISPUTED") {
        throw new Error("Transaksi yang telah di-refund/dispute tidak dapat diproses kembali");
      }
      // Baca konfigurasi delivery produk untuk seat dan durasi
      const app = await trx.query.apps.findFirst({ where: eq(apps.id, locked.appId) });
      if (locked.mode === "sandbox" && app?.mode !== "sandbox") {
        throw new Error("Transaksi sandbox tidak dapat menerbitkan lisensi produk live");
      }
      if (locked.paymentProvider === "sandbox" && locked.mode !== "sandbox") {
        throw new Error("Provider simulasi tidak diizinkan untuk transaksi live");
      }
      const estimatedGatewayFee =
        locked.paymentProvider === "sandbox" || locked.mode === "sandbox"
          ? 0
          : estimateGatewayFee(locked.grossAmount, paymentChannel);

      const licenseDisabled = app?.deliveryConfig?.licenseKey?.enabled === false;
      const shouldIssueLicense = !licenseDisabled;

      const grantDays = resolveAppGrantDays(app, locked.grantDays || 365);
      let licenseKey: string | null = null;
      let licId: string | null = null;
      let generatedApiKey: string | undefined = undefined;
      let isRenewal = false;
      let expiresAt = new Date(now.getTime() + grantDays * 24 * 60 * 60 * 1000);

      if (shouldIssueLicense) {
        const provisioned = await LicenseService.provisionForPayment({
          transactionId: locked.id,
          appId: locked.appId,
          customerEmail: locked.customerEmail,
          mode: locked.mode,
          app,
          grantDays,
          now,
          trx,
        });

        licenseKey = provisioned.licenseKey;
        licId = provisioned.licenseId;
        expiresAt = provisioned.expiresAt;
        generatedApiKey = provisioned.apiKey;
        isRenewal = provisioned.isRenewal;
      } else if (app?.deliveryConfig?.apiAccess?.enabled) {
        generatedApiKey = `tt_cust_${randomBytes(16).toString("hex")}`;
      }

      await trx
        .update(transactions)
        .set({
          paymentStatus: "PAID",
          paymentChannel,
          estimatedGatewayFee,
          licenseId: licId,
          paidAt: now,
          updatedAt: now,
          ...(generatedApiKey && !shouldIssueLicense
            ? {
                metadata: {
                  ...((locked.metadata as Record<string, unknown> | null) || {}),
                  apiKey: generatedApiKey,
                },
              }
            : {}),
        })
        .where(eq(transactions.id, tx.id));

      // Catat entri buku besar MoR (idempoten) untuk pendapatan bersih builder
      await recordLedgerEntry(
        {
          builderId: locked.builderId,
          transactionId: locked.id,
          mode: locked.mode,
          entryType: "SALE_NET_CREDIT",
          amount: locked.netAmount,
          idempotencyKey: `sale_credit:${locked.id}`,
          note: `Pembayaran ${paymentChannel} diterima (gross=${locked.grossAmount}, fee=${locked.platformFee})`,
        },
        trx
      );

      const paymentData = {
        ...locked,
        paymentChannel,
        estimatedGatewayFee,
        licenseId: licId,
        paymentStatus: "PAID",
        paidAt: now,
      };
      await WebhookService.emitPayment(
        "payment.success",
        { transaction: paymentData, app, eventId: `payment.success:${locked.id}` },
        trx
      );
      if (licId) {
        const issued = await trx.query.licenses.findFirst({ where: eq(licenses.id, licId) });
        if (issued) {
          const licEvent = isRenewal ? "license.renewed" : "license.issued";
          await WebhookService.emit(
            licEvent,
            {
              license: issued,
              app,
              actorType: "SYSTEM",
              eventId: `${licEvent}:${locked.id}:${issued.id}`,
              payload: { transactionId: locked.id, grantDays, expiresAt: expiresAt.toISOString() },
            },
            trx
          );
        }
      }
      const maskedKey = licenseKey ? `${licenseKey.slice(0, 4)}****` : "N/A (SaaS Web)";
      console.log(`[Webhook] Payment confirmed for TX: ${tx.id}, License issued: ${maskedKey}`);

      return {
        status: "success",
        message: "Transaction verified and license issued",
        transactionId: tx.id,
        licenseId: licId,
        licenseKey,
        isRenewal,
        expiresAt: expiresAt.toISOString(),
        customerEmail: tx.customerEmail,
        appId: tx.appId,
        apiKey: generatedApiKey,
        newlyFulfilled: true,
      };
    });

    if (result?.newlyFulfilled) {
      await sendLicenseIssuedEmail(result);
      const app = await db.query.apps.findFirst({ where: eq(apps.id, tx.appId) });
      const { NotifierService } = await import("../../services/notifications/notifier");
      NotifierService.notifyPaymentSuccess({
        transactionId: tx.id,
        appName: app?.name || tx.appId,
        grossAmount: tx.grossAmount,
        customerEmail: tx.customerEmail,
        paymentChannel,
      }).catch(() => null);

      // BUG B1: lisensi hasil pembayaran (jalur revenue utama) harus memicu
      // webhook license.issued + audit — konsisten dengan LicenseService.issueDirect.
      const issuedLic = result.licenseId
        ? await db.query.licenses.findFirst({ where: eq(licenses.id, result.licenseId) })
        : await db.query.licenses.findFirst({ where: eq(licenses.transactionId, tx.id) });
      if (issuedLic) {
        await AuditService.record(
          result.isRenewal ? "license.renewed" : "license.issued",
          {
            licenseId: issuedLic.id,
            licenseKey: issuedLic.licenseKey,
            appId: issuedLic.appId,
            actorType: "SYSTEM",
          },
          {
            customerEmail: issuedLic.customerEmail,
            paymentChannel,
            transactionId: tx.id,
            expiresAt: result.expiresAt,
          }
        );
      }
    }

    return result;
  } catch (err: any) {
    // Backstop idempotensi: unique(transaction_id) menangkap balapan insert.
    if (err?.code === "23505") {
      const existing = await db.query.licenses.findFirst({
        where: eq(licenses.transactionId, tx.id),
      });
      return {
        status: "success",
        message: "Transaction already verified and processed (idempotent)",
        transactionId: tx.id,
        licenseKey: existing?.licenseKey,
      };
    }
    throw err;
  }
}

/**
 * Mengubah transaksi PENDING menjadi EXPIRED/FAILED secara atomik (idempoten).
 * Bila berhasil bertransisi dari PENDING, lisensi aktif terkait dicabut dan kupon di-rollback.
 */
export async function markPendingTransactionTerminal(
  txId: string,
  targetStatus: "EXPIRED" | "FAILED"
): Promise<boolean> {
  const [updated] = await db
    .update(transactions)
    .set({
      paymentStatus: targetStatus,
      updatedAt: new Date(),
    })
    .where(and(eq(transactions.id, txId), eq(transactions.paymentStatus, "PENDING")))
    .returning({
      id: transactions.id,
      appId: transactions.appId,
      couponCode: transactions.couponCode,
    });

  if (!updated) return false;

  await db
    .update(licenses)
    .set({ status: "REVOKED", updatedAt: new Date() })
    .where(and(eq(licenses.transactionId, txId), eq(licenses.status, "ACTIVE")));

  if (updated.couponCode) {
    const { CouponService } = await import("../../services/monetization/coupon");
    await CouponService.rollback(updated.couponCode, updated.appId);
  }

  return true;
}
