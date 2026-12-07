-- Multi-Plan Pricing (SKU), Dual-Currency PPP, PWYW, Credit Packs & Coupons

CREATE TABLE IF NOT EXISTS product_prices (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    name TEXT NOT NULL,
    pricing_model TEXT NOT NULL DEFAULT 'one_time', -- one_time, subscription, perpetual_maintenance, credit_pack, pwyw
    billing_interval TEXT,                         -- month, year, NULL
    amount_idr BIGINT NOT NULL DEFAULT 0,
    amount_usd_cents BIGINT NOT NULL DEFAULT 0,
    min_amount_idr BIGINT,
    license_type TEXT NOT NULL DEFAULT 'node_locked',
    max_seats INTEGER NOT NULL DEFAULT 3,
    maintenance_days INTEGER,
    credits_grant BIGINT,
    features JSONB NOT NULL DEFAULT '{}'::jsonb,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_product_prices_app
    ON product_prices (app_id, active, sort_order, created_at);

CREATE TABLE IF NOT EXISTS product_coupons (
    id TEXT PRIMARY KEY,
    app_id TEXT NOT NULL,
    code TEXT NOT NULL,
    discount_type TEXT NOT NULL DEFAULT 'percent', -- percent, fixed
    discount_value BIGINT NOT NULL,
    max_redemptions INTEGER,
    redeemed_count INTEGER NOT NULL DEFAULT 0,
    expires_at TIMESTAMPTZ,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (app_id, code)
);

CREATE INDEX IF NOT EXISTS idx_product_coupons_app
    ON product_coupons (app_id, active);
