import {
  pgTable,
  text,
  integer,
  jsonb,
  timestamp,
  uuid,
  index,
  uniqueIndex,
} from "drizzle-orm/pg-core";
import { builders } from "./builders";
import { transactions } from "./transactions";

/** A durable money-out attempt. UNKNOWN is never automatically resubmitted. */
export const paymentOperations = pgTable(
  "payment_operations",
  {
    id: text("id").primaryKey(),
    kind: text("kind", { enum: ["PAYOUT", "REFUND"] }).notNull(),
    provider: text("provider").notNull(),
    transactionIds: jsonb("transaction_ids").$type<string[]>().notNull(),
    amount: integer("amount").notNull(),
    request: jsonb("request").$type<Record<string, unknown>>().notNull(),
    status: text("status", { enum: ["PROCESSING", "UNKNOWN", "COMPLETED", "FAILED"] }).notNull(),
    providerId: text("provider_id"),
    lastError: text("last_error"),
    nextCheckAt: timestamp("next_check_at", { withTimezone: true }).defaultNow().notNull(),
    createdAt: timestamp("created_at", { withTimezone: true }).defaultNow().notNull(),
    updatedAt: timestamp("updated_at", { withTimezone: true }).defaultNow().notNull(),
  },
  (t) => [index("idx_payment_operations_reconcile").on(t.status, t.nextCheckAt)]
);

/**
 * Append-only MoR financial ledger entries per builder.
 * Tracks net sale credits, payout debits/reversals, and refund/dispute clawbacks (negative balance).
 */
export const morLedgerEntries = pgTable(
  "mor_ledger_entries",
  {
    id: text("id").primaryKey(),
    builderId: uuid("builder_id")
      .notNull()
      .references(() => builders.id, { onDelete: "cascade" }),
    transactionId: text("transaction_id").references(() => transactions.id, {
      onDelete: "set null",
    }),
    operationId: text("operation_id"),
    mode: text("mode", { enum: ["sandbox", "live"] })
      .default("live")
      .notNull(),
    entryType: text("entry_type", {
      enum: [
        "SALE_NET_CREDIT",
        "PLATFORM_FEE",
        "GATEWAY_FEE_EST",
        "PAYOUT_DEBIT",
        "PAYOUT_FEE",
        "PAYOUT_REVERSAL",
        "PAYOUT_DEBT_OFFSET",
        "REFUND_CLAWBACK",
        "DISPUTE_CLAWBACK",
      ],
    }).notNull(),
    /** Signed amount in IDR (+ credit to builder, - debit/clawback). */
    amount: integer("amount").notNull(),
    idempotencyKey: text("idempotency_key").notNull(),
    note: text("note"),
    createdAt: timestamp("created_at", { withTimezone: true }).defaultNow().notNull(),
  },
  (t) => [
    uniqueIndex("uniq_mor_ledger_idempotency").on(t.idempotencyKey),
    index("idx_mor_ledger_builder_mode").on(t.builderId, t.mode, t.entryType),
    index("idx_mor_ledger_tx").on(t.transactionId),
  ]
);
