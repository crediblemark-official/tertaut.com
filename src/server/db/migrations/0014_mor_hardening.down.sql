DROP INDEX IF EXISTS "uniq_coupons_global_code";
DROP TABLE IF EXISTS "mor_ledger_entries";
DROP INDEX IF EXISTS "idx_transactions_license_id";
ALTER TABLE "transactions" DROP COLUMN IF EXISTS "license_id";
ALTER TABLE "transactions" DROP COLUMN IF EXISTS "estimated_gateway_fee";
