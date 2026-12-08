-- Tertaut v3.2: Customers, Entitlements, Offerings Mapping & Lease Sync Policy

ALTER TABLE projects ADD COLUMN IF NOT EXISTS product_mode TEXT NOT NULL DEFAULT 'hybrid';
ALTER TABLE projects ADD COLUMN IF NOT EXISTS billing_track TEXT NOT NULL DEFAULT 'managed_mor';
ALTER TABLE projects ADD COLUMN IF NOT EXISTS lease_ttl_policy TEXT NOT NULL DEFAULT 'sync_subscription';
ALTER TABLE projects ADD COLUMN IF NOT EXISTS lease_max_days INTEGER NOT NULL DEFAULT 7;

CREATE TABLE IF NOT EXISTS customers (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    email TEXT NOT NULL,
    external_user_id TEXT,
    name TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_customers_app_email
    ON customers (app_id, LOWER(email));
CREATE INDEX IF NOT EXISTS idx_customers_external_user
    ON customers (app_id, external_user_id)
    WHERE external_user_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS entitlements (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    key TEXT NOT NULL,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (app_id, key)
);

CREATE INDEX IF NOT EXISTS idx_entitlements_app_id ON entitlements (app_id);

CREATE TABLE IF NOT EXISTS offering_entitlements (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    price_id TEXT NOT NULL,
    entitlement_id TEXT NOT NULL,
    quota_amount BIGINT,
    auto_issue_license BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (price_id, entitlement_id)
);

CREATE INDEX IF NOT EXISTS idx_offering_entitlements_price ON offering_entitlements (price_id);

CREATE TABLE IF NOT EXISTS customer_entitlements (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    customer_id TEXT NOT NULL,
    entitlement_id TEXT NOT NULL,
    source_type TEXT NOT NULL DEFAULT 'manual',
    source_id TEXT,
    status TEXT NOT NULL DEFAULT 'ACTIVE',
    expires_at TIMESTAMPTZ,
    grace_until TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (customer_id, entitlement_id)
);

CREATE INDEX IF NOT EXISTS idx_customer_entitlements_customer ON customer_entitlements (customer_id);
CREATE INDEX IF NOT EXISTS idx_customer_entitlements_app ON customer_entitlements (app_id, status);

ALTER TABLE licenses ADD COLUMN IF NOT EXISTS customer_id TEXT;
CREATE INDEX IF NOT EXISTS idx_licenses_customer_id ON licenses (customer_id) WHERE customer_id IS NOT NULL;

ALTER TABLE usage_metering_records ADD COLUMN IF NOT EXISTS customer_id TEXT;
