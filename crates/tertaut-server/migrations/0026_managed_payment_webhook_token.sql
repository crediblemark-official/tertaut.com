-- Add webhook_token to managed_payment_accounts for simple x-webhook-token verification.

ALTER TABLE managed_payment_accounts
    ADD COLUMN IF NOT EXISTS webhook_token TEXT NOT NULL DEFAULT '';
