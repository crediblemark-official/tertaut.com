-- Ensure builders.user_id exists on fresh databases for session -> builder mapping
ALTER TABLE builders ADD COLUMN IF NOT EXISTS user_id TEXT;
CREATE INDEX IF NOT EXISTS idx_builders_user_id ON builders (user_id);
