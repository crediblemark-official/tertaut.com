import { existsSync } from "fs";
import { resolve } from "path";
import { sql } from "drizzle-orm";
import { migrate } from "drizzle-orm/postgres-js/migrator";
import { db } from "../db";

/**
 * Jalankan migrasi skema database secara otomatis pada startup jika tabel belum ada,
 * serta memastikan tabel projects dan view apps harmonis di seluruh database.
 */
export async function runAutoMigrations(): Promise<void> {
  try {
    const migrationsFolder = resolve(import.meta.dir, "../db/migrations");
    if (existsSync(migrationsFolder)) {
      console.log("[DB] Memeriksa dan menjalankan migrasi skema database...");
      await migrate(db, { migrationsFolder });
      console.log("[DB] Migrasi skema database berhasil diaplikasikan!");
    }
  } catch (error: unknown) {
    const msg = error instanceof Error ? error.message : String(error);
    console.error("[DB] Migrasi database gagal:", msg);
    if (process.env.NODE_ENV === "production") {
      throw new Error(`[DB] Startup halted: Migrasi skema database gagal: ${msg}`);
    }
  }

  // Idempotent safeguard: Pastikan tabel projects & view apps harmonis di semua database/environment
  try {
    await db.execute(sql`
      DO $$
      DECLARE
        apps_kind "char";
        projects_kind "char";
      BEGIN
        SELECT relkind INTO apps_kind FROM pg_class WHERE relname = 'apps' AND relnamespace = 'public'::regnamespace;
        SELECT relkind INTO projects_kind FROM pg_class WHERE relname = 'projects' AND relnamespace = 'public'::regnamespace;

        IF apps_kind = 'r' AND projects_kind IS NULL THEN
          ALTER TABLE public.apps RENAME TO projects;
          projects_kind := 'r';
          apps_kind := NULL;
        END IF;

        IF projects_kind = 'r' THEN
          ALTER TABLE public.projects ADD COLUMN IF NOT EXISTS "api_key" text DEFAULT '' NOT NULL;
          ALTER TABLE public.projects ADD COLUMN IF NOT EXISTS "app_type" text DEFAULT 'saas_web' NOT NULL;
          ALTER TABLE public.projects ADD COLUMN IF NOT EXISTS "brand_color" text DEFAULT '#0D9488';
          ALTER TABLE public.projects ADD COLUMN IF NOT EXISTS "logo_url" text;
          ALTER TABLE public.projects ADD COLUMN IF NOT EXISTS "app_url" text;
          ALTER TABLE public.projects ADD COLUMN IF NOT EXISTS "is_suspended" boolean DEFAULT false NOT NULL;
          ALTER TABLE public.projects DROP COLUMN IF EXISTS "metering_config";

          CREATE INDEX IF NOT EXISTS "idx_projects_builder_id" ON public.projects ("builder_id");
          CREATE INDEX IF NOT EXISTS "idx_projects_mode" ON public.projects ("mode");
        END IF;

        IF projects_kind IS NOT NULL AND apps_kind IS NULL THEN
          CREATE OR REPLACE VIEW public.apps AS SELECT * FROM public.projects;
        END IF;

        -- Ensure transactions columns exist
        IF EXISTS (SELECT 1 FROM pg_class WHERE relname = 'transactions' AND relnamespace = 'public'::regnamespace AND relkind = 'r') THEN
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "customer_name" text;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "metadata" jsonb;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "mode" text DEFAULT 'live' NOT NULL;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "payment_code" text;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "qr_data_url" text;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "payment_expires_at" timestamp with time zone;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "disbursement_external_id" text;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "refund_status" text DEFAULT 'NONE' NOT NULL;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "refund_operation_id" text;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "payout_operation_id" text;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "estimated_gateway_fee" integer DEFAULT 0 NOT NULL;
          ALTER TABLE public.transactions ADD COLUMN IF NOT EXISTS "license_id" text;
          CREATE INDEX IF NOT EXISTS "idx_transactions_license_id" ON public.transactions ("license_id");
        END IF;

        -- Ensure mor_ledger_entries exists
        CREATE TABLE IF NOT EXISTS public.mor_ledger_entries (
          "id" text PRIMARY KEY NOT NULL,
          "builder_id" uuid NOT NULL REFERENCES public.builders("id") ON DELETE CASCADE,
          "transaction_id" text REFERENCES public.transactions("id") ON DELETE SET NULL,
          "operation_id" text,
          "mode" text DEFAULT 'live' NOT NULL,
          "entry_type" text NOT NULL,
          "amount" integer NOT NULL,
          "idempotency_key" text NOT NULL,
          "note" text,
          "created_at" timestamp with time zone DEFAULT now() NOT NULL
        );
        CREATE UNIQUE INDEX IF NOT EXISTS "uniq_mor_ledger_idempotency" ON public.mor_ledger_entries ("idempotency_key");
        CREATE INDEX IF NOT EXISTS "idx_mor_ledger_builder_mode" ON public.mor_ledger_entries ("builder_id", "mode", "entry_type");
        CREATE INDEX IF NOT EXISTS "idx_mor_ledger_tx" ON public.mor_ledger_entries ("transaction_id");

        IF EXISTS (SELECT 1 FROM pg_class WHERE relname = 'coupons' AND relnamespace = 'public'::regnamespace AND relkind = 'r') THEN
          ALTER TABLE public.coupons DROP CONSTRAINT IF EXISTS "coupons_code_unique";
          CREATE UNIQUE INDEX IF NOT EXISTS "uniq_coupons_global_code" ON public.coupons ("code") WHERE "app_id" IS NULL;
        END IF;

        -- Ensure builders columns exist
        IF EXISTS (SELECT 1 FROM pg_class WHERE relname = 'builders' AND relnamespace = 'public'::regnamespace AND relkind = 'r') THEN
          ALTER TABLE public.builders ADD COLUMN IF NOT EXISTS "secret_api_key" text DEFAULT '' NOT NULL;
          ALTER TABLE public.builders ADD COLUMN IF NOT EXISTS "is_suspended" boolean DEFAULT false NOT NULL;
        END IF;

        -- Ensure licenses columns exist
        IF EXISTS (SELECT 1 FROM pg_class WHERE relname = 'licenses' AND relnamespace = 'public'::regnamespace AND relkind = 'r') THEN
          ALTER TABLE public.licenses ADD COLUMN IF NOT EXISTS "mode" text DEFAULT 'live' NOT NULL;
          ALTER TABLE public.licenses ADD COLUMN IF NOT EXISTS "license_version" integer DEFAULT 1 NOT NULL;
          ALTER TABLE public.licenses ADD COLUMN IF NOT EXISTS "features" jsonb DEFAULT '{}'::jsonb;
          ALTER TABLE public.licenses ADD COLUMN IF NOT EXISTS "offline_jwt_grace_token" text;
          ALTER TABLE public.licenses ADD COLUMN IF NOT EXISTS "api_key" text;
        END IF;

        -- Ensure webhook_endpoints columns exist
        IF EXISTS (SELECT 1 FROM pg_class WHERE relname = 'webhook_endpoints' AND relnamespace = 'public'::regnamespace AND relkind = 'r') THEN
          ALTER TABLE public.webhook_endpoints ADD COLUMN IF NOT EXISTS "app_id" text;
          CREATE INDEX IF NOT EXISTS "idx_webhook_endpoints_app" ON public.webhook_endpoints ("app_id");
        END IF;

        -- Clear stale pre-release announcement banner now that platform is released
        IF EXISTS (SELECT 1 FROM pg_class WHERE relname = 'platform_settings' AND relnamespace = 'public'::regnamespace AND relkind = 'r') THEN
          UPDATE public.platform_settings
          SET value = ''
          WHERE key = 'announcement_banner' AND (value ILIKE '%rilis segera%' OR value ILIKE '%coba sandboxnya%');
        END IF;
      END $$;
    `);
  } catch (err: unknown) {
    const msg = err instanceof Error ? err.message : String(err);
    console.warn("[DB] Safeguard harmonisasi schema:", msg);
  }
}
