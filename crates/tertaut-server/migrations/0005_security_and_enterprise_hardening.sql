-- Tertaut v3.1 Security, Multi-Tenancy, Baseline Core Tables & Enterprise Hardening

CREATE TABLE IF NOT EXISTS builders (
    id UUID PRIMARY KEY,
    api_key TEXT NOT NULL,
    email TEXT NOT NULL,
    name TEXT NOT NULL DEFAULT 'Vendor',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS projects (
    id TEXT PRIMARY KEY,
    api_key TEXT NOT NULL,
    builder_id UUID NOT NULL,
    name TEXT NOT NULL,
    slug TEXT NOT NULL,
    mode TEXT NOT NULL DEFAULT 'live',
    app_type TEXT NOT NULL DEFAULT 'desktop_onprem',
    price_cents BIGINT NOT NULL DEFAULT 299000,
    currency TEXT NOT NULL DEFAULT 'IDR',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_projects_builder_id ON projects (builder_id);

ALTER TABLE projects ADD COLUMN IF NOT EXISTS price_cents BIGINT NOT NULL DEFAULT 299000;
ALTER TABLE projects ADD COLUMN IF NOT EXISTS currency TEXT NOT NULL DEFAULT 'IDR';
ALTER TABLE projects ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

CREATE TABLE IF NOT EXISTS licenses (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    mode TEXT NOT NULL DEFAULT 'live',
    license_key TEXT NOT NULL UNIQUE,
    customer_email TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'ACTIVE',
    max_seats INTEGER NOT NULL DEFAULT 3,
    expires_at TIMESTAMPTZ,
    features JSONB NOT NULL DEFAULT '{}'::jsonb,
    license_type TEXT NOT NULL DEFAULT 'node_locked',
    maintenance_expires_at TIMESTAMPTZ,
    grace_period_days INTEGER NOT NULL DEFAULT 7,
    domain_binding TEXT,
    imported_from TEXT,
    lease_uuid UUID,
    external_event_id TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_licenses_app_id ON licenses (app_id);
CREATE INDEX IF NOT EXISTS idx_licenses_customer_email ON licenses (LOWER(customer_email));

ALTER TABLE licenses ADD COLUMN IF NOT EXISTS license_type TEXT NOT NULL DEFAULT 'node_locked';
ALTER TABLE licenses ADD COLUMN IF NOT EXISTS maintenance_expires_at TIMESTAMPTZ;
ALTER TABLE licenses ADD COLUMN IF NOT EXISTS grace_period_days INTEGER NOT NULL DEFAULT 7;
ALTER TABLE licenses ADD COLUMN IF NOT EXISTS domain_binding TEXT;
ALTER TABLE licenses ADD COLUMN IF NOT EXISTS imported_from TEXT;
ALTER TABLE licenses ADD COLUMN IF NOT EXISTS lease_uuid UUID;
ALTER TABLE licenses ADD COLUMN IF NOT EXISTS external_event_id TEXT;
ALTER TABLE licenses ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

CREATE TABLE IF NOT EXISTS license_activations (
    id TEXT PRIMARY KEY,
    license_id TEXT NOT NULL,
    hwid_hash TEXT NOT NULL,
    device_name TEXT,
    ip_address TEXT,
    last_validated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (license_id, hwid_hash)
);
CREATE INDEX IF NOT EXISTS idx_license_activations_license_id ON license_activations (license_id);

CREATE TABLE IF NOT EXISTS license_leases (
    id TEXT PRIMARY KEY,
    license_id TEXT NOT NULL,
    hwid_hash TEXT NOT NULL,
    device_name TEXT,
    lease_key TEXT NOT NULL,
    ip_address TEXT,
    last_heartbeat_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_license_leases_license_id ON license_leases (license_id);

CREATE TABLE IF NOT EXISTS portal_sessions (
    token_hash TEXT PRIMARY KEY,
    email TEXT NOT NULL,
    app_id TEXT,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_portal_sessions_email ON portal_sessions (LOWER(email));

CREATE TABLE IF NOT EXISTS airgap_used_nonces (
    challenge_id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    used_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS outbound_webhook_deliveries (
    id UUID PRIMARY KEY,
    webhook_id UUID NOT NULL,
    app_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    status TEXT NOT NULL,
    attempts INTEGER NOT NULL DEFAULT 1,
    response_code INTEGER,
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    delivered_at TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_outbound_webhook_deliveries_app ON outbound_webhook_deliveries (app_id, created_at DESC);

CREATE TABLE IF NOT EXISTS scim_tokens (
    id UUID PRIMARY KEY,
    builder_id UUID NOT NULL,
    label TEXT NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_scim_tokens_builder ON scim_tokens (builder_id);

CREATE TABLE IF NOT EXISTS scim_directory_users (
    id TEXT PRIMARY KEY,
    builder_id UUID NOT NULL,
    user_name TEXT NOT NULL,
    display_name TEXT NOT NULL,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (builder_id, user_name)
);

CREATE TABLE IF NOT EXISTS saml_configs (
    builder_id UUID PRIMARY KEY,
    idp_entity_id TEXT NOT NULL DEFAULT '',
    idp_sso_url TEXT NOT NULL DEFAULT '',
    idp_certificate_pem TEXT NOT NULL DEFAULT '',
    enabled BOOLEAN NOT NULL DEFAULT FALSE,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
