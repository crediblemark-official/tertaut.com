-- Checkout sessions: lets headless clients poll payment status after opening hosted checkout.
CREATE TABLE IF NOT EXISTS checkout_sessions (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    customer_email TEXT NOT NULL,
    price_id TEXT,
    amount_cents BIGINT NOT NULL DEFAULT 0,
    currency TEXT NOT NULL DEFAULT 'IDR',
    provider TEXT,
    checkout_url TEXT,
    mode TEXT NOT NULL DEFAULT 'live',
    status TEXT NOT NULL DEFAULT 'PENDING',
    license_key TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    paid_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_checkout_sessions_pending
    ON checkout_sessions (app_id, customer_email, status, created_at DESC);
