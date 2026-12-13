-- Standalone Managed Payment domain (completely separate from licensing/projects).

CREATE TABLE IF NOT EXISTS managed_payment_accounts (
    id TEXT PRIMARY KEY,
    builder_id UUID NOT NULL UNIQUE,
    live_api_key TEXT NOT NULL UNIQUE,
    test_api_key TEXT NOT NULL UNIQUE,
    mode TEXT NOT NULL DEFAULT 'sandbox',
    webhook_url TEXT,
    webhook_secret TEXT NOT NULL,
    success_return_url TEXT,
    cancel_return_url TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS managed_payments (
    id TEXT PRIMARY KEY,
    builder_id UUID NOT NULL,
    order_id TEXT,
    description TEXT,
    customer_email TEXT,
    amount_cents BIGINT NOT NULL,
    fee_cents BIGINT NOT NULL DEFAULT 0,
    net_amount_cents BIGINT NOT NULL DEFAULT 0,
    currency TEXT NOT NULL DEFAULT 'IDR',
    provider TEXT NOT NULL DEFAULT 'qris',
    mode TEXT NOT NULL DEFAULT 'sandbox',
    status TEXT NOT NULL DEFAULT 'PENDING',
    payment_link_url TEXT NOT NULL,
    success_return_url TEXT,
    cancel_return_url TEXT,
    expires_at TIMESTAMPTZ NOT NULL,
    paid_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_managed_payments_builder_order
    ON managed_payments (builder_id, order_id)
    WHERE order_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_managed_payments_builder_created
    ON managed_payments (builder_id, created_at DESC);

CREATE TABLE IF NOT EXISTS managed_payment_webhook_deliveries (
    id UUID PRIMARY KEY,
    builder_id UUID NOT NULL,
    payment_id TEXT,
    event_type TEXT NOT NULL,
    target_url TEXT NOT NULL,
    payload JSONB NOT NULL,
    status TEXT NOT NULL,
    response_code INTEGER,
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_mp_webhook_deliveries_builder
    ON managed_payment_webhook_deliveries (builder_id, created_at DESC);
