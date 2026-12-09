-- Vendor Business Profile, Invoice/Notification Preferences & Team Collaborators

ALTER TABLE builders
    ADD COLUMN IF NOT EXISTS business_name TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS support_email TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS website_url TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS invoice_footer TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS billing_address TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS tax_id TEXT NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS notify_on_sale BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN IF NOT EXISTS notify_on_webhook_fail BOOLEAN NOT NULL DEFAULT TRUE;

CREATE TABLE IF NOT EXISTS builder_team_members (
    id UUID PRIMARY KEY,
    builder_id UUID NOT NULL,
    member_email TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'developer',
    status TEXT NOT NULL DEFAULT 'INVITED',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (builder_id, member_email)
);

CREATE INDEX IF NOT EXISTS idx_builder_team_builder_id
    ON builder_team_members (builder_id, created_at DESC);
