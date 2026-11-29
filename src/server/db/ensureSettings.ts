import { db } from "./index";
import { platformSettings } from "./schema/settings";
import { config } from "../config";
import {
  GATEWAY_IDS,
  GATEWAY_LIST,
  normalizeGatewayId,
} from "../services/payments/gateways/registry";

/**
 * Pengaturan Platform non-kredensial.
 *
 * Di-seed secara non-destruktif (onConflictDoNothing), sehingga aman dijalankan
 * setiap kali server startup atau deploy tanpa menghapus atau menimpa data yang
 * sudah diatur admin.
 */
const BASE_PLATFORM_SETTINGS: Array<{ key: string; value: string; description: string }> = [
  {
    key: "platform_fee_percent",
    value: "5",
    description: "Potongan platform fee default (%)",
  },
  {
    key: "platform_fixed_fee_idr",
    value: "0",
    description: "Potongan platform fee tetap per transaksi (Rp)",
  },
  {
    key: "xendit_processing_fee_idr",
    value: "4000",
    description: "Biaya pemrosesan tetap Xendit per transaksi sebelum PPN (Rp)",
  },
  {
    key: "pass_gateway_fee_to_builder",
    value: "true",
    description:
      "Biaya gateway & payout Xendit dipotong dari bagian builder; Tertaut hanya ambil 5%",
  },
  {
    key: "min_paid_checkout_amount",
    value: "15000",
    description: "Nominal minimum checkout berbayar (Rp) untuk mencegah micro-tx rugi",
  },
  {
    key: "payout_fee_idr",
    value: "0",
    description:
      "Override biaya transfer payout tetap (0 = hitung otomatis tarif Xendit 1% min 2.500 + 4.000 + PPN)",
  },
  {
    key: "payout_fee_waive_above_idr",
    value: "0",
    description: "Ambang nominal pencairan gratis biaya transfer payout (0 = tidak dibebaskan)",
  },
  {
    key: "min_payout_threshold",
    value: "50000",
    description: "Batas minimum pencairan saldo builder (Rp)",
  },
  {
    key: "payout_hold_days",
    value: "0",
    description: "Masa tahan settlement sebelum saldo siap dicairkan (0-30 hari)",
  },
  {
    key: "auto_payout_enabled",
    value: "true",
    description: "Aktifkan scheduler pencairan otomatis berkala (true/false)",
  },
  {
    key: "auto_payout_interval_hours",
    value: "24",
    description: "Interval eksekusi auto-payout berkala dalam jam (1-168)",
  },
  {
    key: "announcement_banner",
    value: "",
    description: "Pengumuman global platform",
  },
  {
    key: "announcement_type",
    value: "warning",
    description: "Tipe banner pengumuman (info, warning, success)",
  },
  {
    key: "sandbox_mode",
    value: config.isSandbox ? "true" : "false",
    description: "Mode sandbox pembayaran (true/false)",
  },
  {
    key: "checkout_mode",
    value: "custom",
    description: "Mode checkout default (custom/hosted)",
  },
  {
    key: "active_payment_gateway",
    value: "xendit",
    description: "Payment gateway aktif default (xendit; sandbox untuk simulasi)",
  },
];

/** Deskripsi kolom kredensial, ditulis dari nama gateway di registry. */
function describeCredential(key: string): string {
  const pretty = key
    .replace(/^xendit_/, "")
    .replace(/_/g, " ")
    .trim();
  return pretty ? `${pretty.charAt(0).toUpperCase()}${pretty.slice(1)}` : key;
}

/**
 * Kredensial gateway — key-nya diambil dari registry, nilainya SELALU kosong.
 *
 * Nilai sandbox gateway pernah ditulis literal di file ini sehingga
 * ikut ter-commit ke repo. Sekarang key tetap dibuat (agar panel menampilkan
 * kolomnya) tapi isinya datang dari environment — lihat `seedGatewayCredentialsFromEnv`.
 *
 * Menghapus gateway dari registry otomatis menghapus key kredensialnya di sini.
 */
const CREDENTIAL_PLATFORM_SETTINGS = GATEWAY_LIST.flatMap((gateway) =>
  Object.keys(gateway.credentials).map((key) => ({
    key,
    value: "",
    description: describeCredential(key),
  }))
);

const DEFAULT_PLATFORM_SETTINGS = [...BASE_PLATFORM_SETTINGS, ...CREDENTIAL_PLATFORM_SETTINGS];

/**
 * Isi kredensial gateway dari environment bila tersedia.
 *
 * Nilai yang sudah diisi admin lewat dashboard tidak ditimpa. Key yang masih
 * kosong diisi dari env — itu berarti "belum dikonfigurasi".
 */
async function seedGatewayCredentialsFromEnv(): Promise<void> {
  const { eq } = await import("drizzle-orm");

  for (const gateway of GATEWAY_LIST) {
    for (const [key, envKeys] of Object.entries(gateway.credentials)) {
      const fromEnv = envKeys.map((e) => (process.env[e] || "").trim()).find(Boolean);
      if (!fromEnv) continue;

      const existing = await db.query.platformSettings.findFirst({
        where: eq(platformSettings.key, key),
      });
      if (existing && existing.value.trim() !== "") continue; // sudah diisi admin

      await db
        .insert(platformSettings)
        .values({ key, value: fromEnv, updatedAt: new Date() })
        .onConflictDoUpdate({
          target: platformSettings.key,
          set: { value: fromEnv, updatedAt: new Date() },
        });
    }
  }
}

/**
 * Memastikan default platform settings terisi tanpa menimpa data yang sudah
 * diatur admin.
 */
export async function ensurePlatformSettings(): Promise<void> {
  try {
    await db
      .insert(platformSettings)
      .values(DEFAULT_PLATFORM_SETTINGS)
      .onConflictDoNothing({ target: platformSettings.key });

    await seedGatewayCredentialsFromEnv();

    // Gateway aktif dari env — divalidasi lewat registry, bukan daftar literal.
    const envGateway = normalizeGatewayId(
      process.env.ACTIVE_PAYMENT_GATEWAY || process.env.PAYMENT_GATEWAY
    );
    const { eq } = await import("drizzle-orm");
    if (envGateway && (GATEWAY_IDS as readonly string[]).includes(envGateway)) {
      await db
        .insert(platformSettings)
        .values({
          key: "active_payment_gateway",
          value: envGateway,
          description: "Payment gateway aktif default (xendit; sandbox untuk simulasi)",
        })
        .onConflictDoUpdate({
          target: platformSettings.key,
          set: { value: envGateway },
        });
    } else {
      const existing = await db.query.platformSettings.findFirst({
        where: eq(platformSettings.key, "active_payment_gateway"),
      });
      if (!normalizeGatewayId(existing?.value)) {
        await db
          .insert(platformSettings)
          .values({
            key: "active_payment_gateway",
            value: "xendit",
            description: "Payment gateway aktif default (xendit; sandbox untuk simulasi)",
          })
          .onConflictDoUpdate({
            target: platformSettings.key,
            set: { value: "xendit" },
          });
      }
    }
  } catch (err: any) {
    console.warn("[Settings] Gagal memastikan default platform settings:", err?.message || err);
  }
}
