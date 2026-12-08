CREATE TABLE IF NOT EXISTS credit_wallet_transactions (
    id UUID PRIMARY KEY,
    app_id TEXT NOT NULL,
    customer_email TEXT NOT NULL,
    tx_type TEXT NOT NULL,
    credits_delta BIGINT NOT NULL,
    payment_reference TEXT,
    idempotency_key TEXT,
    reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_wallet_tx_payment_ref
    ON credit_wallet_transactions (app_id, payment_reference)
    WHERE payment_reference IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uq_wallet_tx_idempotency
    ON credit_wallet_transactions (app_id, tx_type, idempotency_key)
    WHERE idempotency_key IS NOT NULL;

CREATE TABLE IF NOT EXISTS saml_assertion_replays (
    assertion_id TEXT PRIMARY KEY,
    issuer TEXT NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_saml_replays_expires ON saml_assertion_replays (expires_at);
