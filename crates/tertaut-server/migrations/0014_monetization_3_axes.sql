-- Tertaut v3.3: 3-Axis Monetization (MoR Fee Split, Starter Tier, Distribution Bandwidth Quota)

ALTER TABLE vendor_subscriptions ADD COLUMN IF NOT EXISTS distribution_addon_gb INTEGER NOT NULL DEFAULT 0;
ALTER TABLE vendor_subscriptions ADD COLUMN IF NOT EXISTS mor_fee_bps INTEGER NOT NULL DEFAULT 300;

ALTER TABLE billing_ledger_entries ADD COLUMN IF NOT EXISTS psp_fee_cents BIGINT NOT NULL DEFAULT 0;
ALTER TABLE billing_ledger_entries ADD COLUMN IF NOT EXISTS platform_fee_cents BIGINT NOT NULL DEFAULT 0;

CREATE TABLE IF NOT EXISTS distribution_usage_monthly (
    builder_id UUID NOT NULL,
    month_key TEXT NOT NULL,
    bytes_transferred BIGINT NOT NULL DEFAULT 0,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (builder_id, month_key)
);
