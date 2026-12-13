-- Managed Payment (payment_only) mode support on projects and checkout_sessions.

ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS success_return_url TEXT,
    ADD COLUMN IF NOT EXISTS cancel_return_url TEXT;

ALTER TABLE checkout_sessions
    ADD COLUMN IF NOT EXISTS order_id TEXT,
    ADD COLUMN IF NOT EXISTS description TEXT,
    ADD COLUMN IF NOT EXISTS fee_cents BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS net_amount_cents BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS success_return_url TEXT,
    ADD COLUMN IF NOT EXISTS cancel_return_url TEXT,
    ADD COLUMN IF NOT EXISTS expires_at TIMESTAMPTZ;

CREATE UNIQUE INDEX IF NOT EXISTS idx_checkout_sessions_app_order_id
    ON checkout_sessions (app_id, order_id)
    WHERE order_id IS NOT NULL;
