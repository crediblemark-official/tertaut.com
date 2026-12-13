-- Support holding and releasing managed payment funds for compliance/dispute review.

ALTER TABLE managed_payments
    ADD COLUMN IF NOT EXISTS held BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS held_reason TEXT,
    ADD COLUMN IF NOT EXISTS held_at TIMESTAMPTZ;

CREATE INDEX IF NOT EXISTS idx_managed_payments_held
    ON managed_payments (builder_id, mode, held)
    WHERE status = 'PAID';
