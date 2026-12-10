-- Vendor whitelabel checkout branding: logo, brand color, and post-payment redirect URL
ALTER TABLE builders
    ADD COLUMN IF NOT EXISTS logo_url TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS brand_color TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS checkout_success_url TEXT NOT NULL DEFAULT '';
