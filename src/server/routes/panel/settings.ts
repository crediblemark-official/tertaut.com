import { db } from "../../db";
import { platformSettings } from "../../db/schema/settings";
import { eq, inArray } from "drizzle-orm";
import { config } from "../../config";
import {
  DEFAULT_GATEWAY_ID,
  GATEWAY_IDS,
  allCredentialKeys,
  normalizeGatewayId,
} from "../../services/payments/gateways/registry";
import { xenditGateway } from "../../services/payments/gateways/xenditGateway";

const DEFAULT_SETTINGS: Record<string, string> = {
  platform_fee_percent: "5",
  platform_fixed_fee_idr: "0",
  xendit_processing_fee_idr: "4000",
  pass_gateway_fee_to_builder: "true",
  min_paid_checkout_amount: "15000",
  payout_fee_idr: "0",
  payout_fee_waive_above_idr: "0",
  min_payout_threshold: "50000",
  payout_hold_days: "0",
  auto_payout_enabled: "true",
  auto_payout_interval_hours: "24",
  announcement_banner: "",
  announcement_type: "info", // info | warning | alert
  payout_schedule_note: "Pencairan massal dieksekusi setiap hari Jumat pukul 17:00 WIB",
  // Gateway default & daftar credential berasal dari registry — lihat
  // `GATEWAY_REGISTRY`. Menambah gateway tidak perlu menyentuh baris ini.
  active_payment_gateway: DEFAULT_GATEWAY_ID,
  // Sandbox global tidak boleh membaca config gateway tertentu. Dulu baris ini
  sandbox_mode: config.isSandbox ? "true" : "false", // true (Sandbox / Pengujian) | false (Production / Live)
  ...Object.fromEntries(allCredentialKeys().map((k) => [k, ""])),
  checkout_mode: "custom", // custom (Full Custom Native UI) | hosted (Redirect ke Halaman Hosted Xendit)
  xendit_qris_enabled: "auto", // auto | true | false
  xendit_va_enabled: "auto", // auto | true | false
  xendit_retail_enabled: "auto", // auto | true | false
};

/**
 * Ambil seluruh pengaturan platform (Super Admin)
 */
export async function handleGetPlatformSettings() {
  const rows = await db.select().from(platformSettings);
  const settingsMap: Record<string, string> = { ...DEFAULT_SETTINGS };

  for (const r of rows) {
    if (Object.hasOwn(DEFAULT_SETTINGS, r.key)) settingsMap[r.key] = r.value;
  }

  // Kredensial environment (.env / Dokploy) selalu menjadi acuan utama (di luar test runner)
  if (!config.isTest) {
    if (process.env.XENDIT_SANDBOX_SECRET_KEY || process.env.XENDIT_SECRET_KEY) {
      settingsMap.xendit_secret_key =
        process.env.XENDIT_SANDBOX_SECRET_KEY || process.env.XENDIT_SECRET_KEY || "";
    }
    if (
      process.env.XENDIT_SANDBOX_WEBHOOK_VERIFICATION_TOKEN ||
      process.env.XENDIT_WEBHOOK_VERIFICATION_TOKEN ||
      process.env.XENDIT_WEBHOOK_TOKEN
    ) {
      settingsMap.xendit_webhook_token =
        process.env.XENDIT_SANDBOX_WEBHOOK_VERIFICATION_TOKEN ||
        process.env.XENDIT_WEBHOOK_VERIFICATION_TOKEN ||
        process.env.XENDIT_WEBHOOK_TOKEN ||
        "";
    }
  }

  settingsMap.active_payment_gateway =
    normalizeGatewayId(settingsMap.active_payment_gateway) || DEFAULT_GATEWAY_ID;
  const isSandbox = !config.isProd || settingsMap.sandbox_mode !== "false";
  settingsMap.xendit_configured = String(
    Boolean(
      isSandbox
        ? (process.env.XENDIT_SANDBOX_SECRET_KEY || settingsMap.xendit_secret_key) &&
            (process.env.XENDIT_SANDBOX_WEBHOOK_VERIFICATION_TOKEN ||
              settingsMap.xendit_webhook_token)
        : (process.env.XENDIT_PRODUCTION_SECRET_KEY || process.env.XENDIT_SECRET_KEY) &&
            (process.env.XENDIT_PRODUCTION_WEBHOOK_VERIFICATION_TOKEN ||
              settingsMap.xendit_webhook_token)
    )
  );

  return {
    success: true,
    settings: settingsMap,
    items: rows.filter((r) => Object.hasOwn(DEFAULT_SETTINGS, r.key)),
  };
}

/**
 * Daftar key read-only / metadata yang dihasilkan runtime (misal status konfigurasi)
 * dan bukan kolom pengaturan yang bisa disimpan ke platform_settings.
 */
const READONLY_SETTINGS_KEYS = new Set(["xendit_configured"]);

/**
 * Perbarui pengaturan platform (Super Admin)
 */
export async function handleUpdatePlatformSettings({ body, set }: any) {
  const rawUpdates: Record<string, string> = body?.settings || body || {};

  if (
    typeof rawUpdates !== "object" ||
    rawUpdates === null ||
    Object.keys(rawUpdates).length === 0
  ) {
    set.status = 400;
    return { success: false, error: "Data pengaturan tidak valid." };
  }

  // Pisahkan key read-only / metadata yang dikembalikan dari handleGetPlatformSettings
  const updates: Record<string, string> = {};
  for (const [key, value] of Object.entries(rawUpdates)) {
    if (!READONLY_SETTINGS_KEYS.has(key)) {
      updates[key] = value;
    }
  }

  // Jika semua key yang dikirim adalah read-only (tidak ada perubahan aktual)
  if (Object.keys(updates).length === 0) {
    return handleGetPlatformSettings();
  }

  const unknownKeys = Object.keys(updates).filter((key) => !Object.hasOwn(DEFAULT_SETTINGS, key));
  if (unknownKeys.length) {
    set.status = 400;
    return { success: false, error: "Pengaturan tidak didukung: " + unknownKeys.join(", ") };
  }

  // Validasi active payment gateway — memakai registry sebagai satu sumber.
  if (updates.active_payment_gateway !== undefined) {
    const pg = normalizeGatewayId(updates.active_payment_gateway);
    if (!pg) {
      set.status = 400;
      return {
        success: false,
        error: `Gateway pembayaran harus bernilai salah satu dari: ${GATEWAY_IDS.join(", ")}.`,
      };
    }
    updates.active_payment_gateway = pg;
  }

  // Validasi checkout mode (custom vs hosted)
  if (updates.checkout_mode !== undefined) {
    const cm = String(updates.checkout_mode).toLowerCase().trim();
    if (cm !== "custom" && cm !== "hosted") {
      set.status = 400;
      return { success: false, error: "Mode checkout harus bernilai 'custom' atau 'hosted'." };
    }
    updates.checkout_mode = cm;
  }

  // Validasi mode sandbox
  if (updates.sandbox_mode !== undefined) {
    const sm = String(updates.sandbox_mode).toLowerCase().trim();
    if (sm !== "true" && sm !== "false") {
      set.status = 400;
      return { success: false, error: "Mode sandbox harus bernilai 'true' atau 'false'." };
    }
    updates.sandbox_mode = sm;
  }

  // Validasi fee percent
  if (updates.platform_fee_percent !== undefined) {
    const feeNum = Number(updates.platform_fee_percent);
    if (isNaN(feeNum) || feeNum < 0 || feeNum > 50) {
      set.status = 400;
      return { success: false, error: "Fee platform harus berupa angka antara 0% hingga 50%." };
    }
  }

  // Validasi fixed fee, processing fee, min checkout, & payout fee
  if (updates.platform_fixed_fee_idr !== undefined) {
    const n = Number(updates.platform_fixed_fee_idr);
    if (isNaN(n) || n < 0 || n > 25000) {
      set.status = 400;
      return { success: false, error: "Fixed fee platform harus antara Rp 0 hingga Rp 25.000." };
    }
    updates.platform_fixed_fee_idr = String(Math.round(n));
  }
  if (updates.xendit_processing_fee_idr !== undefined) {
    const n = Number(updates.xendit_processing_fee_idr);
    if (isNaN(n) || n < 0 || n > 10000) {
      set.status = 400;
      return {
        success: false,
        error: "Xendit processing fee harus antara Rp 0 hingga Rp 10.000.",
      };
    }
    updates.xendit_processing_fee_idr = String(Math.round(n));
  }
  if (updates.min_paid_checkout_amount !== undefined) {
    const n = Number(updates.min_paid_checkout_amount);
    if (isNaN(n) || n < 5000 || n > 100000) {
      set.status = 400;
      return {
        success: false,
        error: "Minimum checkout berbayar harus antara Rp 5.000 hingga Rp 100.000.",
      };
    }
    updates.min_paid_checkout_amount = String(Math.round(n));
  }
  if (updates.payout_fee_idr !== undefined) {
    const n = Number(updates.payout_fee_idr);
    if (isNaN(n) || n < 0 || n > 25000) {
      set.status = 400;
      return { success: false, error: "Biaya payout harus antara Rp 0 hingga Rp 25.000." };
    }
    updates.payout_fee_idr = String(Math.round(n));
  }
  if (updates.payout_fee_waive_above_idr !== undefined) {
    const n = Number(updates.payout_fee_waive_above_idr);
    if (isNaN(n) || n < 0) {
      set.status = 400;
      return { success: false, error: "Ambang gratis biaya payout tidak boleh negatif." };
    }
    updates.payout_fee_waive_above_idr = String(Math.round(n));
  }
  if (updates.pass_gateway_fee_to_builder !== undefined) {
    const val = String(updates.pass_gateway_fee_to_builder).toLowerCase().trim();
    if (val !== "true" && val !== "false") {
      set.status = 400;
      return {
        success: false,
        error: "pass_gateway_fee_to_builder harus bernilai 'true' atau 'false'.",
      };
    }
    updates.pass_gateway_fee_to_builder = val;
  }

  // Validasi threshold
  if (updates.min_payout_threshold !== undefined) {
    const threshNum = Number(updates.min_payout_threshold);
    if (isNaN(threshNum) || threshNum < 10000) {
      set.status = 400;
      return { success: false, error: "Batas minimum payout minimal Rp 10.000." };
    }
  }

  // Validasi masa tahan settlement (payout_hold_days)
  if (updates.payout_hold_days !== undefined) {
    const holdNum = Number(updates.payout_hold_days);
    if (isNaN(holdNum) || holdNum < 0 || holdNum > 30) {
      set.status = 400;
      return { success: false, error: "Masa tahan settlement harus antara 0 hingga 30 hari." };
    }
    updates.payout_hold_days = String(Math.round(holdNum));
  }

  // Validasi auto_payout_enabled
  if (updates.auto_payout_enabled !== undefined) {
    const val = String(updates.auto_payout_enabled).toLowerCase().trim();
    if (val !== "true" && val !== "false") {
      set.status = 400;
      return { success: false, error: "auto_payout_enabled harus bernilai 'true' atau 'false'." };
    }
    updates.auto_payout_enabled = val;
  }

  // Validasi auto_payout_interval_hours
  if (updates.auto_payout_interval_hours !== undefined) {
    const hours = Number(updates.auto_payout_interval_hours);
    if (isNaN(hours) || hours < 1 || hours > 168) {
      set.status = 400;
      return {
        success: false,
        error: "Interval auto-payout harus antara 1 hingga 168 jam.",
      };
    }
    updates.auto_payout_interval_hours = String(Math.round(hours));
  }

  const now = new Date();

  for (const [key, val] of Object.entries(updates)) {
    const strVal = String(val ?? "");
    await db
      .insert(platformSettings)
      .values({
        key,
        value: strVal,
        updatedAt: now,
      })
      .onConflictDoUpdate({
        target: platformSettings.key,
        set: {
          value: strVal,
          updatedAt: now,
        },
      });
  }

  // Bersihkan cache in-memory payment channels jika ada perubahan settings gateway
  xenditGateway.clearChannelsCache();

  return handleGetPlatformSettings();
}

/**
 * Sinkronisasi channel pembayaran & uji koneksi kredensial aktif ke API Xendit
 */
export async function handleSyncPaymentChannels() {
  xenditGateway.clearChannelsCache();
  const channels = await xenditGateway.getPaymentChannels();
  const { secretKey } = await xenditGateway.getCredentials();

  let probeSuccess = false;
  let probeStatus = "UNCONFIGURED";
  let probeMessage = "Secret key Xendit belum dikonfigurasi.";

  if (secretKey && secretKey.startsWith("xnd_")) {
    if (config.isTest) {
      probeSuccess = true;
      probeStatus = "TEST_MODE";
      probeMessage = "Kredensial terdeteksi pada mode test.";
    } else {
      try {
        const auth = Buffer.from(`${secretKey}:`).toString("base64");
        const res = await fetch("https://api.xendit.co/balance", {
          headers: { Authorization: `Basic ${auth}` },
          signal: AbortSignal.timeout(8000),
        });
        if (res.ok) {
          probeSuccess = true;
          probeStatus = secretKey.startsWith("xnd_production_") ? "LIVE_ACTIVE" : "SANDBOX_ACTIVE";
          probeMessage = secretKey.startsWith("xnd_production_")
            ? "Koneksi ke Xendit Live API terverifikasi."
            : "Koneksi ke Xendit Sandbox API terverifikasi.";
        } else {
          probeStatus = `HTTP_${res.status}`;
          probeMessage = `Kredensial ditolak oleh Xendit API (HTTP ${res.status}).`;
        }
      } catch (err: any) {
        probeStatus = "UNREACHABLE";
        probeMessage = err?.message || "Gagal menghubungi API Xendit.";
      }
    }
  }

  return {
    success: true,
    channels,
    qrisProbe: {
      success: probeSuccess,
      status: probeStatus,
      message: probeMessage,
    },
  };
}

/**
 * Endpoint publik/builder untuk membaca banner pengumuman aktif
 */
export async function handleGetPublicAnnouncement() {
  const [bannerRow, typeRow] = await Promise.all([
    db.query.platformSettings.findFirst({ where: eq(platformSettings.key, "announcement_banner") }),
    db.query.platformSettings.findFirst({ where: eq(platformSettings.key, "announcement_type") }),
  ]);

  const message = bannerRow?.value || "";
  const type = typeRow?.value || "info";

  return {
    success: true,
    hasAnnouncement: Boolean(message.trim()),
    announcement: message.trim() ? { message, type } : null,
  };
}
