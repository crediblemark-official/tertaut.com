ALTER TABLE "transactions" ADD COLUMN IF NOT EXISTS "estimated_gateway_fee" integer DEFAULT 0 NOT NULL;
ALTER TABLE "transactions" ADD COLUMN IF NOT EXISTS "license_id" text;
CREATE INDEX IF NOT EXISTS "idx_transactions_license_id" ON "transactions" ("license_id");

CREATE TABLE IF NOT EXISTS "mor_ledger_entries" (
  "id" text PRIMARY KEY NOT NULL,
  "builder_id" uuid NOT NULL REFERENCES "builders"("id") ON DELETE CASCADE,
  "transaction_id" text REFERENCES "transactions"("id") ON DELETE SET NULL,
  "operation_id" text,
  "mode" text DEFAULT 'live' NOT NULL,
  "entry_type" text NOT NULL,
  "amount" integer NOT NULL,
  "idempotency_key" text NOT NULL,
  "note" text,
  "created_at" timestamp with time zone DEFAULT now() NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS "uniq_mor_ledger_idempotency" ON "mor_ledger_entries" ("idempotency_key");
CREATE INDEX IF NOT EXISTS "idx_mor_ledger_builder_mode" ON "mor_ledger_entries" ("builder_id", "mode", "entry_type");
CREATE INDEX IF NOT EXISTS "idx_mor_ledger_tx" ON "mor_ledger_entries" ("transaction_id");

ALTER TABLE "coupons" DROP CONSTRAINT IF EXISTS "coupons_code_unique";
CREATE UNIQUE INDEX IF NOT EXISTS "uniq_coupons_global_code" ON "coupons" ("code") WHERE "app_id" IS NULL;
