import { reconcilePayouts } from "../services/payments/payouts";
import { reconcileRefunds } from "../services/payments/refunds";
import { and, eq, lt, inArray } from "drizzle-orm";
import { db } from "../db";
import { licenses, transactions } from "../db/schema";
import { platformSettings } from "../db/schema/settings";
import { config } from "../config";
import { getActiveGateway, xenditGateway } from "../services/payments/gateways";
import { handleBatchPayout } from "../routes/panel/payouts";
import { AuditService } from "../services/security/audit";
import { WebhookService } from "../services/notifications/webhooks";
import { LicenseLeaseService } from "../services/licensing/licenseLease";
import { markPendingTransactionTerminal } from "../routes/webhook/fulfill";
import { logger } from "../lib/logger";

export async function expireLicenses(): Promise<void> {
  try {
    await db.transaction(async (trx) => {
      const now = new Date();
      const expired = await trx
        .update(licenses)
        .set({ status: "EXPIRED", updatedAt: now })
        .where(and(eq(licenses.status, "ACTIVE"), lt(licenses.expiresAt, now)))
        .returning({
          id: licenses.id,
          licenseKey: licenses.licenseKey,
          appId: licenses.appId,
          customerEmail: licenses.customerEmail,
          status: licenses.status,
        });
      if (expired.length > 0) {
        logger.info(`[Expiry] ${expired.length} license(s) marked EXPIRED.`);
      }
      // Persist lifecycle events in the same transaction as expiry.
      for (const lic of expired) {
        await AuditService.record(
          "license.expired",
          { licenseId: lic.id, licenseKey: lic.licenseKey, appId: lic.appId, actorType: "SYSTEM" },
          { expiresAt: now.toISOString() },
          trx
        );
        await WebhookService.emit(
          "license.expired",
          {
            license: lic as any,
            actorType: "SYSTEM",
            payload: { expiresAt: now.toISOString() },
          },
          trx
        );
      }
    });
  } catch (err: any) {
    logger.error("[Expiry] failed", err);
  }
}

/** Fase 2: lepas lease floating yang tidak pernah heartbeat sampai TTL habis. */
export async function expireLeases(): Promise<void> {
  try {
    const released = await LicenseLeaseService.deleteExpired();
    if (released > 0) {
      logger.info(`[Lease] ${released} floating lease(s) expired & released.`);
    }
  } catch (err: any) {
    logger.error("[Lease] failed", err);
  }
}

/** A7: Tandai transaksi PENDING yang melewati paymentExpiresAt sebagai EXPIRED dan rollback kupon. */
export async function expirePendingTransactions(): Promise<void> {
  try {
    const now = new Date();
    const stale = await db
      .select({ id: transactions.id })
      .from(transactions)
      .where(and(eq(transactions.paymentStatus, "PENDING"), lt(transactions.paymentExpiresAt, now)))
      .limit(100);

    let expiredCount = 0;
    for (const row of stale) {
      const transitioned = await markPendingTransactionTerminal(row.id, "EXPIRED");
      if (transitioned) expiredCount++;
    }
    if (expiredCount > 0) {
      logger.info(`[Checkout] ${expiredCount} pending transaction(s) marked EXPIRED.`);
    }
  } catch (err: any) {
    logger.error("[Checkout] expirePendingTransactions failed", err);
  }
}

/** Fase 3: deliverer outbox webhook (retry exponential backoff). */
export async function dispatchWebhooks(): Promise<void> {
  try {
    const sent = await WebhookService.dispatchDue();
    if (sent > 0) {
      logger.info(`[Webhook] ${sent} delivery(ies) diproses.`);
    }
  } catch (err: any) {
    logger.error("[Webhook] dispatcher failed", err);
  }
}

/**
 * Pencairan otomatis berkala (Auto-Payout) untuk saldo transaksi live yang
 * telah melewati settlement hold, mencapai batas minimum, dan memiliki rekening valid.
 */
export async function runScheduledAutoPayout(options?: {
  force?: boolean;
}): Promise<{
  skipped?: boolean;
  reason?: string;
  processedCount?: number;
  totalDisbursed?: number;
}> {
  try {
    if (config.isTest && !options?.force) {
      return { skipped: true, reason: "TEST_ENV" };
    }

    const settingRows = await db
      .select()
      .from(platformSettings)
      .where(
        inArray(platformSettings.key, [
          "auto_payout_enabled",
          "auto_payout_interval_hours",
          "last_auto_payout_at",
        ])
      );
    const settingsMap = Object.fromEntries(settingRows.map((r) => [r.key, r.value]));

    if (settingsMap.auto_payout_enabled === "false") {
      return { skipped: true, reason: "AUTO_PAYOUT_DISABLED" };
    }

    const gateway = await getActiveGateway();
    if (gateway.id === "sandbox") {
      return { skipped: true, reason: "SANDBOX_GATEWAY" };
    }
    if (!options?.force && gateway.id === "xendit" && (await xenditGateway.isSandboxConfigured())) {
      return { skipped: true, reason: "XENDIT_IN_SANDBOX_MODE" };
    }

    const intervalHours = Math.min(
      168,
      Math.max(1, Number(settingsMap.auto_payout_interval_hours || 24) || 24)
    );
    const lastRunMs = settingsMap.last_auto_payout_at
      ? Date.parse(settingsMap.last_auto_payout_at)
      : 0;
    if (!options?.force && lastRunMs && Date.now() - lastRunMs < intervalHours * 3_600_000) {
      return { skipped: true, reason: "COOLDOWN_NOT_ELAPSED" };
    }

    const result = await handleBatchPayout();
    const now = new Date();
    await db
      .insert(platformSettings)
      .values({
        key: "last_auto_payout_at",
        value: now.toISOString(),
        description: "Timestamp eksekusi auto-payout berkala terakhir",
        updatedAt: now,
      })
      .onConflictDoUpdate({
        target: platformSettings.key,
        set: { value: now.toISOString(), updatedAt: now },
      });

    if ((result.processedCount || 0) > 0) {
      logger.info(
        `[AutoPayout] ${result.processedCount} builder dicairkan (Rp ${result.totalDisbursed}).`
      );
    }
    return {
      skipped: false,
      processedCount: result.processedCount,
      totalDisbursed: result.totalDisbursed,
    };
  } catch (err: any) {
    logger.error("[AutoPayout] failed", err);
    return { skipped: true, reason: err?.message || "AUTO_PAYOUT_ERROR" };
  }
}

export interface ScheduledTasksController {
  stop: () => void;
}

/** Menjalankan background recurring tasks (expiry lisensi, floating leases, outbox webhook, auto-payout) */
export function startScheduledTasks(): ScheduledTasksController {
  // Pemicu awal saat startup
  expireLicenses();
  const licenseInterval = setInterval(expireLicenses, 10 * 60 * 1000); // 10 menit

  expireLeases();
  const leaseInterval = setInterval(expireLeases, 2 * 60 * 1000); // 2 menit

  expirePendingTransactions();
  const pendingTxInterval = setInterval(expirePendingTransactions, 2 * 60 * 1000); // 2 menit

  dispatchWebhooks();
  const reconcile = () => Promise.allSettled([reconcilePayouts(), reconcileRefunds()]);
  void reconcile();
  const moneyInterval = setInterval(reconcile, 60_000);
  const webhookInterval = setInterval(dispatchWebhooks, 60 * 1000); // 1 menit
  const autoPayoutInterval = setInterval(() => void runScheduledAutoPayout(), 15 * 60 * 1000); // Cek tiap 15 menit

  return {
    stop: () => {
      clearInterval(licenseInterval);
      clearInterval(leaseInterval);
      clearInterval(pendingTxInterval);
      clearInterval(webhookInterval);
      clearInterval(moneyInterval);
      clearInterval(autoPayoutInterval);
    },
  };
}
