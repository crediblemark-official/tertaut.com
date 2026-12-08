ALTER TABLE payout_requests
    ADD COLUMN IF NOT EXISTS external_disbursement_id TEXT,
    ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

CREATE TABLE IF NOT EXISTS reseller_commission_entries (
    id UUID PRIMARY KEY,
    reseller_id TEXT NOT NULL,
    parent_builder_id UUID NOT NULL,
    app_id TEXT NOT NULL,
    customer_email TEXT NOT NULL,
    seats INTEGER NOT NULL DEFAULT 1,
    gross_amount_cents BIGINT NOT NULL DEFAULT 0,
    commission_bps INTEGER NOT NULL DEFAULT 0,
    commission_amount_cents BIGINT NOT NULL DEFAULT 0,
    currency TEXT NOT NULL DEFAULT 'IDR',
    entry_type TEXT NOT NULL DEFAULT 'EARNED',
    status TEXT NOT NULL DEFAULT 'ACCRUED',
    reference_id TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_reseller_commissions_reseller ON reseller_commission_entries (reseller_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_reseller_commissions_builder ON reseller_commission_entries (parent_builder_id, created_at DESC);
