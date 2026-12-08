ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS test_api_key TEXT NOT NULL DEFAULT '';

UPDATE projects
SET test_api_key = 'tt_test_' || REPLACE(gen_random_uuid()::TEXT, '-', '')
WHERE test_api_key = '';

ALTER TABLE billing_ledger_entries
    ADD COLUMN IF NOT EXISTS is_test BOOLEAN NOT NULL DEFAULT FALSE;

CREATE INDEX IF NOT EXISTS idx_ble_app_test_created
    ON billing_ledger_entries (app_id, is_test, created_at DESC);
