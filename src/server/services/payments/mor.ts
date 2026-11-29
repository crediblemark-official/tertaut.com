import { and, eq, inArray, sql } from "drizzle-orm";
import { db, type DBExecutor } from "../../db";
import { morLedgerEntries, platformSettings } from "../../db/schema";

export const DEFAULT_PLATFORM_FEE_PERCENT = 5;
export const DEFAULT_MIN_PAYOUT_THRESHOLD = 50_000;
export const DEFAULT_PAYOUT_HOLD_DAYS = 0;

/** Membaca persentase komisi MoR aktif dari platform_settings (fallback ke 5%). */
export async function resolvePlatformFeePercent(): Promise<number> {
  try {
    const row = await db.query.platformSettings.findFirst({
      where: eq(platformSettings.key, "platform_fee_percent"),
    });
    if (row?.value !== undefined && row.value.trim() !== "") {
      const parsed = Number(row.value);
      if (Number.isFinite(parsed) && parsed >= 0 && parsed <= 50) {
        return parsed;
      }
    }
  } catch {}
  return DEFAULT_PLATFORM_FEE_PERCENT;
}

/** Membaca batas minimum payout dari platform_settings (fallback Rp 50.000). */
export async function resolveMinPayoutThreshold(): Promise<number> {
  try {
    const row = await db.query.platformSettings.findFirst({
      where: eq(platformSettings.key, "min_payout_threshold"),
    });
    const parsed = Number(row?.value);
    if (Number.isFinite(parsed) && parsed >= 10_000) {
      return Math.round(parsed);
    }
  } catch {}
  return DEFAULT_MIN_PAYOUT_THRESHOLD;
}

/** Membaca masa tunggu settlement (hari) sebelum dana siap dicairkan (0-30 hari). */
export async function resolvePayoutHoldDays(): Promise<number> {
  try {
    const row = await db.query.platformSettings.findFirst({
      where: eq(platformSettings.key, "payout_hold_days"),
    });
    if (row?.value !== undefined && row.value.trim() !== "") {
      const parsed = Number(row.value);
      if (Number.isFinite(parsed) && parsed >= 0 && parsed <= 30) {
        return Math.round(parsed);
      }
    }
  } catch {}
  return DEFAULT_PAYOUT_HOLD_DAYS;
}

/** Menentukan apakah transaksi sudah melewati masa tahan settlement (cooling-off). */
export function isTransactionMatured(
  tx: { paidAt?: Date | null; createdAt: Date },
  holdDays: number,
  nowMs: number = Date.now()
): boolean {
  if (!Number.isFinite(holdDays) || holdDays <= 0) return true;
  const settledAt = (tx.paidAt || tx.createdAt).getTime();
  return nowMs - settledAt >= holdDays * 86_400_000;
}

export type MorLedgerEntryType =
  | "SALE_NET_CREDIT"
  | "PLATFORM_FEE"
  | "GATEWAY_FEE_EST"
  | "PAYOUT_DEBIT"
  | "PAYOUT_REVERSAL"
  | "PAYOUT_DEBT_OFFSET"
  | "REFUND_CLAWBACK"
  | "DISPUTE_CLAWBACK";

/** Mencatat entri buku besar MoR secara idempoten (berdasarkan idempotencyKey). */
export async function recordLedgerEntry(
  input: {
    builderId: string;
    transactionId?: string | null;
    operationId?: string | null;
    mode?: "sandbox" | "live";
    entryType: MorLedgerEntryType;
    amount: number;
    idempotencyKey: string;
    note?: string | null;
  },
  executor: DBExecutor = db
): Promise<void> {
  if (!Number.isFinite(input.amount) || input.amount === 0) return;
  await executor
    .insert(morLedgerEntries)
    .values({
      id: `ldg_${crypto.randomUUID()}`,
      builderId: input.builderId,
      transactionId: input.transactionId ?? null,
      operationId: input.operationId ?? null,
      mode: input.mode ?? "live",
      entryType: input.entryType,
      amount: Math.round(input.amount),
      idempotencyKey: input.idempotencyKey,
      note: input.note ?? null,
    })
    .onConflictDoNothing({ target: morLedgerEntries.idempotencyKey });
}

const DEBT_ENTRY_TYPES: MorLedgerEntryType[] = [
  "REFUND_CLAWBACK",
  "DISPUTE_CLAWBACK",
  "PAYOUT_DEBT_OFFSET",
];

/**
 * Menghitung sisa kewajiban (saldo minus/clawback) builder dari refund atau dispute
 * pasca-pencairan yang belum terkompensasi oleh pemotongan payout berikutnya.
 */
export async function getBuilderLedgerDebt(
  builderId: string,
  mode: "sandbox" | "live" = "live",
  executor: DBExecutor = db
): Promise<number> {
  try {
    const rows = await executor
      .select({
        netDebtBalance: sql<number>`coalesce(sum(${morLedgerEntries.amount}), 0)::bigint`,
      })
      .from(morLedgerEntries)
      .where(
        and(
          eq(morLedgerEntries.builderId, builderId),
          eq(morLedgerEntries.mode, mode),
          inArray(morLedgerEntries.entryType, DEBT_ENTRY_TYPES)
        )
      );
    const row = Array.isArray(rows) ? rows[0] : undefined;
    const net = Number(row?.netDebtBalance ?? 0);
    return net < 0 ? Math.abs(net) : 0;
  } catch {
    return 0;
  }
}
