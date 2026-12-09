-- Add webhook_url column to projects for product config sync and snapshot
ALTER TABLE projects ADD COLUMN IF NOT EXISTS webhook_url TEXT;
