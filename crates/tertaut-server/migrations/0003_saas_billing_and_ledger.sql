-- Tertaut SaaS Vendor Subscriptions & Dual-Track Billing Settlement Ledger

CREATE TABLE IF NOT EXISTS vendor_subscriptions (
    user_id TEXT PRIMARY KEY,
    plan_tier TEXT NOT NULL DEFAULT 'free',
    status TEXT NOT NULL DEFAULT 'active',
    billing_provider TEXT,
    external_subscription_id TEXT,
    current_period_end TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS billing_ledger_entries (
    id UUID PRIMARY KEY,
    app_id TEXT NOT NULL,
    provider TEXT NOT NULL,
    track TEXT NOT NULL,
    event_type TEXT NOT NULL,
    customer_email TEXT,
    gross_amount_cents BIGINT NOT NULL DEFAULT 0,
    fee_cents BIGINT NOT NULL DEFAULT 0,
    net_amount_cents BIGINT NOT NULL DEFAULT 0,
    currency TEXT NOT NULL DEFAULT 'USD',
    license_key TEXT,
    external_event_id TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_billing_ledger_app_created
    ON billing_ledger_entries (app_id, created_at DESC);
