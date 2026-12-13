-- Opt-in connection from a licensing product to Managed Payment (default FALSE).

ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS use_managed_payment BOOLEAN NOT NULL DEFAULT FALSE;

ALTER TABLE managed_payments
    ADD COLUMN IF NOT EXISTS source_app_id TEXT,
    ADD COLUMN IF NOT EXISTS source_price_id TEXT,
    ADD COLUMN IF NOT EXISTS source_license_key TEXT;
