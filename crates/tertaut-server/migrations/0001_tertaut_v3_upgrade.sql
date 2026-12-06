-- Tertaut v3.0 Upgrade Schema (Ed25519, Metering, Dual-Track Billing, Package Proxy, Resellers, Custom Domains, Immutable Audit Log)
-- Designed to extend existing v2.3.0 tables non-destructively.

CREATE TABLE IF NOT EXISTS product_signing_keys (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    key_version INTEGER NOT NULL DEFAULT 1,
    public_key_b64 TEXT NOT NULL,
    private_key_pkcs8_pem TEXT NOT NULL,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (app_id, key_version)
);
CREATE INDEX IF NOT EXISTS idx_product_signing_keys_app_id ON product_signing_keys (app_id);

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.tables WHERE table_name = 'licenses') THEN
        ALTER TABLE licenses ADD COLUMN IF NOT EXISTS license_type TEXT NOT NULL DEFAULT 'node_locked';
        ALTER TABLE licenses ADD COLUMN IF NOT EXISTS maintenance_expires_at TIMESTAMPTZ;
        ALTER TABLE licenses ADD COLUMN IF NOT EXISTS grace_period_days INTEGER NOT NULL DEFAULT 7;
        ALTER TABLE licenses ADD COLUMN IF NOT EXISTS domain_binding TEXT;
        ALTER TABLE licenses ADD COLUMN IF NOT EXISTS imported_from TEXT;
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS usage_metering_records (
    id TEXT PRIMARY KEY,
    event_id UUID NOT NULL UNIQUE,
    license_id TEXT NOT NULL,
    app_id TEXT NOT NULL,
    hwid_hash TEXT,
    metric_key TEXT NOT NULL,
    delta BIGINT NOT NULL,
    recorded_at TIMESTAMPTZ NOT NULL,
    synced_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_usage_metering_license ON usage_metering_records (license_id, metric_key);

CREATE TABLE IF NOT EXISTS billing_connectors (
    id TEXT PRIMARY KEY,
    builder_id UUID NOT NULL,
    provider TEXT NOT NULL, -- mayar, xendit, midtrans, stripe, polar, paddle, creem
    track TEXT NOT NULL,    -- local_id, global
    webhook_secret TEXT NOT NULL DEFAULT '',
    api_key TEXT NOT NULL DEFAULT '',
    config_json JSONB NOT NULL DEFAULT '{}'::jsonb,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (builder_id, provider)
);

CREATE TABLE IF NOT EXISTS billing_webhook_events (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    external_event_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    processed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (provider, external_event_id)
);

CREATE TABLE IF NOT EXISTS package_proxy_upstreams (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    ecosystem TEXT NOT NULL, -- npm, composer, cargo, docker, github
    upstream_url TEXT NOT NULL,
    upstream_token TEXT NOT NULL DEFAULT '',
    required_feature TEXT,
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (app_id, ecosystem)
);

CREATE TABLE IF NOT EXISTS reseller_orgs (
    id TEXT PRIMARY KEY,
    parent_builder_id UUID NOT NULL,
    name TEXT NOT NULL,
    contact_email TEXT NOT NULL,
    tier_level INTEGER NOT NULL DEFAULT 1,
    allocated_seats INTEGER NOT NULL DEFAULT 0,
    used_seats INTEGER NOT NULL DEFAULT 0,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_reseller_orgs_parent ON reseller_orgs (parent_builder_id);

CREATE TABLE IF NOT EXISTS custom_domains (
    id TEXT PRIMARY KEY,
    builder_id UUID NOT NULL,
    app_id TEXT,
    domain TEXT NOT NULL UNIQUE,
    verification_token TEXT NOT NULL,
    verified BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS portal_magic_links (
    token_hash TEXT PRIMARY KEY,
    email TEXT NOT NULL,
    app_id TEXT,
    expires_at TIMESTAMPTZ NOT NULL,
    used_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS immutable_audit_logs (
    id TEXT PRIMARY KEY,
    actor_type TEXT NOT NULL,
    actor_id TEXT NOT NULL,
    app_id TEXT,
    action TEXT NOT NULL,
    resource_type TEXT NOT NULL,
    resource_id TEXT NOT NULL,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    prev_hash TEXT NOT NULL,
    entry_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_audit_logs_app ON immutable_audit_logs (app_id, created_at DESC);

CREATE OR REPLACE FUNCTION prevent_audit_log_mutation()
RETURNS TRIGGER AS $$
BEGIN
    RAISE EXCEPTION 'immutable_audit_logs is append-only; UPDATE and DELETE are forbidden';
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS trg_immutable_audit_logs_no_update ON immutable_audit_logs;
CREATE TRIGGER trg_immutable_audit_logs_no_update
    BEFORE UPDATE OR DELETE ON immutable_audit_logs
    FOR EACH ROW EXECUTE FUNCTION prevent_audit_log_mutation();
