-- Team Collaboration Invite Tokens, Outbound Webhook Failure Alert Rate-Limit, & Free Tier MoR Default Alignment

ALTER TABLE builder_team_members
    ADD COLUMN IF NOT EXISTS member_user_id TEXT,
    ADD COLUMN IF NOT EXISTS invite_token_hash TEXT,
    ADD COLUMN IF NOT EXISTS invite_expires_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS accepted_at TIMESTAMPTZ;

CREATE INDEX IF NOT EXISTS idx_builder_team_member_user
    ON builder_team_members (member_user_id)
    WHERE status = 'ACTIVE';

CREATE INDEX IF NOT EXISTS idx_builder_team_member_email
    ON builder_team_members (LOWER(member_email))
    WHERE status = 'ACTIVE';

ALTER TABLE outbound_webhooks
    ADD COLUMN IF NOT EXISTS last_failure_notified_at TIMESTAMPTZ;

DO $$
BEGIN
    IF (
        SELECT data_type
        FROM information_schema.columns
        WHERE table_schema = 'public'
          AND table_name = 'platform_settings'
          AND column_name = 'value'
    ) = 'jsonb' THEN
        UPDATE platform_settings
        SET value = '300'::jsonb
        WHERE key = 'mor_fee_bps' AND value = '500'::jsonb;
    ELSE
        UPDATE platform_settings
        SET value = '300'
        WHERE key = 'mor_fee_bps' AND value IN ('500', '"500"');
    END IF;
END $$;
