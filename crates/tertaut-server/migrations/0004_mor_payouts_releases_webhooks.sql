-- Pilar 2, 3, 4: Payouts, Release Hosting & Auto-Updater, Outbound Webhooks, & Credit Wallets

CREATE TABLE IF NOT EXISTS payout_requests (
    id UUID PRIMARY KEY,
    user_id TEXT NOT NULL,
    destination_type TEXT NOT NULL,
    destination_label TEXT NOT NULL,
    amount_cents BIGINT NOT NULL,
    currency TEXT NOT NULL DEFAULT 'IDR',
    status TEXT NOT NULL DEFAULT 'PENDING',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS product_releases (
    id UUID PRIMARY KEY,
    app_id TEXT NOT NULL,
    version TEXT NOT NULL,
    platform TEXT NOT NULL,
    artifact_url TEXT NOT NULL,
    sha256 TEXT,
    notes TEXT,
    requires_active_maintenance BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_product_releases_app
    ON product_releases (app_id, created_at DESC);

CREATE TABLE IF NOT EXISTS outbound_webhooks (
    id UUID PRIMARY KEY,
    app_id TEXT NOT NULL,
    target_url TEXT NOT NULL,
    event_filter TEXT NOT NULL DEFAULT '*',
    secret TEXT,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS credit_wallets (
    id UUID PRIMARY KEY,
    app_id TEXT NOT NULL,
    customer_email TEXT NOT NULL,
    balance_credits BIGINT NOT NULL DEFAULT 0,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (app_id, customer_email)
);
