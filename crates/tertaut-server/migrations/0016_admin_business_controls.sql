-- Admin Business Controls: Account Trust Moderation (No-KYC), Ledger Refund Sync & Platform Settings

ALTER TABLE builders
    ADD COLUMN IF NOT EXISTS account_status TEXT NOT NULL DEFAULT 'ACTIVE',
    ADD COLUMN IF NOT EXISTS suspended_reason TEXT;

ALTER TABLE billing_ledger_entries
    ADD COLUMN IF NOT EXISTS refunded_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS refund_reason TEXT;

CREATE TABLE IF NOT EXISTS platform_settings (
    key TEXT PRIMARY KEY,
    value JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO platform_settings (key, value)
VALUES
    ('mor_fee_bps', '500'::jsonb),
    ('min_payout_idr', '50000'::jsonb),
    ('auto_hold_flagged_payout', 'true'::jsonb)
ON CONFLICT (key) DO NOTHING;
