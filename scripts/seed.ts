import { SQL } from "bun";
import { createHash, generateKeyPairSync } from "node:crypto";

const databaseUrl =
  process.env.DATABASE_URL || "postgresql://postgres:postgres@localhost:5432/tertaut";

const sql = new SQL(databaseUrl);

const DEMO_BUILDER_ID = "01960000-0000-7000-8000-000000000001";
const DEMO_BUILDER_2_ID = "01960000-0000-7000-8000-000000000002";

function hashApiKey(raw: string): string {
  return createHash("sha256").update(raw).digest("hex");
}

function makeEd25519Keys() {
  const { publicKey, privateKey } = generateKeyPairSync("ed25519");
  const pubDer = publicKey.export({ type: "spki", format: "der" });
  const privPem = privateKey.export({ type: "pkcs8", format: "pem" }) as string;
  return {
    pubB64: pubDer.subarray(-32).toString("base64"),
    privPem,
  };
}

async function main() {
  console.log("Seeding Tertaut demo data...");

  // 1. Builders + Subscriptions
  await sql`
    INSERT INTO builders (id, api_key, email, name)
    VALUES
      (${DEMO_BUILDER_ID}::uuid, ${hashApiKey("bld_demo_tertaut_01")}, 'demo@tertaut.com', 'Studio Nusantara'),
      (${DEMO_BUILDER_2_ID}::uuid, ${hashApiKey("bld_demo_tertaut_02")}, 'indie@nusantara.dev', 'Karya Indie Lab')
    ON CONFLICT (id) DO NOTHING
  `;

  await sql`
    INSERT INTO vendor_subscriptions (user_id, plan_tier, status, billing_provider)
    VALUES
      (${DEMO_BUILDER_ID}, 'scale', 'active', 'admin_override'),
      (${DEMO_BUILDER_2_ID}, 'starter', 'active', 'xendit')
    ON CONFLICT (user_id) DO NOTHING
  `;

  // 2. Projects (Products)
  await sql`
    INSERT INTO projects (id, api_key, builder_id, name, slug, mode, app_type, price_cents, currency)
    VALUES
      ('app_demo_desktop', ${hashApiKey("tt_live_demo_desktop_01")}, ${DEMO_BUILDER_ID}::uuid, 'Studio Audio Pro', 'studio-audio-pro', 'live', 'desktop_onprem', 299000, 'IDR'),
      ('app_demo_saas', ${hashApiKey("tt_live_demo_saas_01")}, ${DEMO_BUILDER_ID}::uuid, 'CloudPulse API', 'cloudpulse-api', 'live', 'saas_web', 149000, 'IDR')
    ON CONFLICT (id) DO NOTHING
  `;

  // 3. Signing Keys
  for (const appId of ["app_demo_desktop", "app_demo_saas"]) {
    const { pubB64, privPem } = makeEd25519Keys();
    await sql`
      INSERT INTO product_signing_keys (id, app_id, key_version, public_key_b64, private_key_pkcs8_pem, active)
      VALUES (${`key_${appId}`}, ${appId}, 1, ${pubB64}, ${privPem}, true)
      ON CONFLICT (id) DO NOTHING
    `;
  }

  // 4. Product Prices & Coupons
  await sql`
    INSERT INTO product_prices (id, app_id, name, pricing_model, billing_interval, amount_idr, amount_usd_cents, max_seats, license_type)
    VALUES
      ('01960000-0000-7000-8000-000000000101'::uuid, 'app_demo_desktop', 'Solo Lifetime', 'one_time', NULL, 299000, 1900, 1, 'node_locked'),
      ('01960000-0000-7000-8000-000000000102'::uuid, 'app_demo_desktop', 'Studio Floating (5 Kursi)', 'perpetual_maintenance', NULL, 999000, 6900, 5, 'floating'),
      ('01960000-0000-7000-8000-000000000103'::uuid, 'app_demo_saas', 'Pro Bulanan', 'subscription', 'month', 149000, 1000, 1, 'node_locked')
    ON CONFLICT (id) DO NOTHING
  `;

  await sql`
    INSERT INTO product_coupons (id, app_id, code, discount_type, discount_value, max_redemptions, redeemed_count)
    VALUES
      ('01960000-0000-7000-8000-000000000201'::uuid, 'app_demo_desktop', 'LAUNCH30', 'percent', 30, 100, 4),
      ('01960000-0000-7000-8000-000000000202'::uuid, 'app_demo_saas', 'INDIE50', 'fixed', 50000, 50, 2)
    ON CONFLICT (id) DO NOTHING
  `;

  // 5. Entitlements & Customers
  await sql`
    INSERT INTO entitlements (id, app_id, key, name, description)
    VALUES
      ('01960000-0000-7000-8000-000000000301'::uuid, 'app_demo_desktop', 'pro_dsp', 'Modul DSP Pro', 'Akses penuh efek mastering offline'),
      ('01960000-0000-7000-8000-000000000302'::uuid, 'app_demo_saas', 'api_quota_10k', 'Kuota API 10K/hari', 'Batas permintaan API tingkat lanjut')
    ON CONFLICT (id) DO NOTHING
  `;

  await sql`
    INSERT INTO customers (id, app_id, email, external_user_id, name)
    VALUES
      ('01960000-0000-7000-8000-000000000401'::uuid, 'app_demo_desktop', 'budi@acme.id', 'usr_budi_01', 'Budi Santoso'),
      ('01960000-0000-7000-8000-000000000402'::uuid, 'app_demo_desktop', 'sari@nusantara.dev', 'usr_sari_02', 'Sari Dewi'),
      ('01960000-0000-7000-8000-000000000403'::uuid, 'app_demo_saas', 'andi@studio.id', 'usr_andi_03', 'Andi Pratama')
    ON CONFLICT (id) DO NOTHING
  `;

  // 6. Licenses
  await sql`
    INSERT INTO licenses (id, app_id, license_key, customer_email, license_type, max_seats, status)
    VALUES
      ('01960000-0000-7000-8000-000000000501'::uuid, 'app_demo_desktop', 'TT-DEMO-9012-A1B2', 'budi@acme.id', 'node_locked', 1, 'ACTIVE'),
      ('01960000-0000-7000-8000-000000000502'::uuid, 'app_demo_desktop', 'TT-TEST-8841-C3D4', 'sari@nusantara.dev', 'floating', 5, 'ACTIVE'),
      ('01960000-0000-7000-8000-000000000503'::uuid, 'app_demo_saas', 'TT-DEMO-7710-E5F6', 'andi@studio.id', 'node_locked', 1, 'ACTIVE')
    ON CONFLICT (id) DO NOTHING
  `;

  // 7. Billing Connectors, Ledger Entries (settled > 1 day ago), & Payout Requests
  await sql`
    INSERT INTO billing_connectors (id, builder_id, provider, track, webhook_secret, enabled)
    VALUES
      ('conn_demo_mayar', ${DEMO_BUILDER_ID}::uuid, 'mayar', 'local_id', 'whsec_demo_mayar', true),
      ('conn_demo_xendit', ${DEMO_BUILDER_ID}::uuid, 'xendit', 'local_id', 'whsec_demo_xendit', true)
    ON CONFLICT (builder_id, provider) DO NOTHING
  `;

  await sql`
    INSERT INTO billing_ledger_entries (id, app_id, provider, track, event_type, customer_email, gross_amount_cents, fee_cents, net_amount_cents, currency, license_key, is_test, created_at)
    VALUES
      ('01960000-0000-7000-8000-000000000701'::uuid, 'app_demo_desktop', 'xendit', 'managed_mor', 'payment.succeeded', 'budi@acme.id', 999000, 29970, 969030, 'IDR', 'TT-DEMO-9012-A1B2', false, NOW() - INTERVAL '3 days'),
      ('01960000-0000-7000-8000-000000000702'::uuid, 'app_demo_saas', 'mayar', 'managed_mor', 'payment.succeeded', 'andi@studio.id', 596000, 17880, 578120, 'IDR', 'TT-DEMO-7710-E5F6', false, NOW() - INTERVAL '2 days')
    ON CONFLICT (id) DO NOTHING
  `;

  await sql`
    INSERT INTO payout_requests (id, user_id, destination_type, destination_label, amount_cents, currency, status)
    VALUES
      ('01960000-0000-7000-8000-000000000801'::uuid, ${DEMO_BUILDER_ID}, 'bank_local', 'BCA · 8291044123 · Budi Santoso', 350000, 'IDR', 'PENDING'),
      ('01960000-0000-7000-8000-000000000802'::uuid, ${DEMO_BUILDER_ID}, 'bank_local', 'MANDIRI · 1300099182 · Sari Dewi', 250000, 'IDR', 'PAID'),
      ('01960000-0000-7000-8000-000000000803'::uuid, ${DEMO_BUILDER_2_ID}, 'usdc', '0x71C7656EC7ab88b098defB751B7401B5f6d8976F', 10000, 'USDC', 'REJECTED')
    ON CONFLICT (id) DO NOTHING
  `;

  // 8. Resellers, Releases, Outbound Webhooks, & Audit Logs
  await sql`
    INSERT INTO reseller_orgs (id, parent_builder_id, name, contact_email, allocated_seats, used_seats)
    VALUES
      ('rsl_demo_01', ${DEMO_BUILDER_ID}::uuid, 'PT Integrator Nusantara', 'mitra@integrator.id', 25, 3)
    ON CONFLICT (id) DO NOTHING
  `;

  await sql`
    INSERT INTO product_releases (id, app_id, version, platform, artifact_url, requires_active_maintenance)
    VALUES
      ('01960000-0000-7000-8000-000000001001'::uuid, 'app_demo_desktop', '1.2.0', 'windows', 'https://cdn.tertaut.com/releases/studio-audio-pro-1.2.0.exe', true),
      ('01960000-0000-7000-8000-000000001002'::uuid, 'app_demo_desktop', '1.2.0', 'macos', 'https://cdn.tertaut.com/releases/studio-audio-pro-1.2.0.dmg', true)
    ON CONFLICT (id) DO NOTHING
  `;

  await sql`
    INSERT INTO outbound_webhooks (id, app_id, target_url, secret, event_filter, enabled)
    VALUES
      ('01960000-0000-7000-8000-000000001101'::uuid, 'app_demo_desktop', 'https://webhook.site/tertaut-demo', 'whsec_outbound_demo', '*', true)
    ON CONFLICT (id) DO NOTHING
  `;

  await sql`
    INSERT INTO immutable_audit_logs (id, actor_type, actor_id, app_id, action, resource_type, resource_id, metadata, prev_hash, entry_hash)
    VALUES
      ('aud_demo_001', 'system', 'seed', 'app_demo_desktop', 'license.issued', 'license', 'TT-DEMO-9012-A1B2', '{"source":"demo_seed"}'::jsonb, '0000000000000000', 'demo_hash_001'),
      ('aud_demo_002', 'system', 'seed', 'app_demo_saas', 'payout.requested', 'payout_request', '01960000-0000-7000-8000-000000000801', '{"amountCents":350000}'::jsonb, 'demo_hash_001', 'demo_hash_002')
    ON CONFLICT (id) DO NOTHING
  `;

  console.log("Seed completed successfully.");
  await sql.close();
}

main().catch((err) => {
  console.error("Seed failed:", err);
  process.exit(1);
});
