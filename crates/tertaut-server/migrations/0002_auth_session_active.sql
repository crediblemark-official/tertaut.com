-- Ensure better-auth.rs SessionManagementPlugin column `active` exists on existing v2.3.0 `session` table
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.tables WHERE table_name = 'session') THEN
        ALTER TABLE "session" ADD COLUMN IF NOT EXISTS active BOOLEAN NOT NULL DEFAULT TRUE;
    END IF;
END $$;
