export interface MorCalculation {
  grossAmount: number;
  platformFee: number;
  netAmount: number;
}

export function calculateMor(
  amount: number,
  feeRatePercent: number,
  fixedFeeIdr = 0,
  gatewayFeeIdr = 0
): MorCalculation {
  const safeRate = Number.isFinite(feeRatePercent) ? Math.min(50, Math.max(0, feeRatePercent)) : 5;
  const safeFixed = Number.isFinite(fixedFeeIdr) && fixedFeeIdr > 0 ? Math.round(fixedFeeIdr) : 0;
  const safeGateway =
    Number.isFinite(gatewayFeeIdr) && gatewayFeeIdr > 0 ? Math.round(gatewayFeeIdr) : 0;
  const feeRate = safeRate / 100;
  const platformFee = Math.min(amount, Math.round(amount * feeRate) + safeFixed);
  const netAmount = Math.max(0, amount - platformFee - safeGateway);
  return { grossAmount: amount, platformFee, netAmount };
}

/**
 * Estimasi biaya payment gateway Xendit Indonesia sesuai tabel harga resmi
 * (Payment Method Fee + Xendit Processing Fee IDR 4.000, ditambah PPN 11%).
 */
export function estimateGatewayFee(
  amount: number,
  channel?: string | null,
  processingFeeIdr = 4000
): number {
  if (!Number.isFinite(amount) || amount <= 0) return 0;
  const ch = (channel || "").trim().toUpperCase();
  if (ch === "FREE" || ch === "FREE_TRIAL") return 0;
  const proc =
    Number.isFinite(processingFeeIdr) && processingFeeIdr > 0 ? Math.round(processingFeeIdr) : 0;

  if (ch === "QRIS" || ch.includes("QR")) {
    return Math.round((amount * 0.007 + proc) * 1.11);
  }
  if (ch.startsWith("VA_") || ch.endsWith("_VA") || KNOWN_VA_BANKS.has(ch)) {
    return Math.round((9000 + proc) * 1.11); // VA Rp 9.000 + Processing Rp 4.000 + PPN 11% = Rp 14.430
  }
  if (KNOWN_RETAILS.has(ch)) {
    return Math.round((9000 + proc) * 1.11); // Retail Rp 9.000 + Processing Rp 4.000 + PPN 11% = Rp 14.430
  }
  if (ch === "CARD" || ch === "CREDIT_CARD") {
    return Math.round((amount * 0.029 + 2000) * 1.11);
  }
  if (KNOWN_EWALLETS.has(ch)) {
    const rate = ch === "OVO" || ch === "SHOPEEPAY" ? 0.02 : 0.015;
    return Math.round((amount * rate + proc) * 1.11);
  }
  return Math.round((amount * 0.015 + proc) * 1.11);
}

/**
 * Estimasi biaya Payout/Disbursement Xendit Indonesia:
 * 1.00% (Min IDR 2.500) + Xendit Processing Fee (IDR 4.000) + PPN 11%.
 */
export function estimateXenditPayoutFee(amount: number, processingFeeIdr = 4000): number {
  if (!Number.isFinite(amount) || amount <= 0) return 0;
  const proc =
    Number.isFinite(processingFeeIdr) && processingFeeIdr > 0 ? Math.round(processingFeeIdr) : 0;
  const methodFee = Math.max(2500, Math.round(amount * 0.01));
  return Math.round((methodFee + proc) * 1.11);
}

/**
 * Menghitung batas nominal minimum per rail pembayaran agar setelah dipotong
 * fee platform 5% dan biaya Xendit (yang ditanggung builder), netAmount builder tetap positif.
 */
export function resolveMinPayableForRail(
  rail: "qris" | "va" | "ewallet" | "retail" | "card",
  feeRatePercent: number,
  fixedFeeIdr = 0,
  processingFeeIdr = 4000,
  minCheckoutAmount = 15_000,
  passGatewayFeeToBuilder = true
): number {
  const safeFloor = Math.max(1000, Math.round(minCheckoutAmount));
  const channelSample =
    rail === "va"
      ? "VA_BCA"
      : rail === "retail"
        ? "ALFAMART"
        : rail === "ewallet"
          ? "OVO"
          : rail === "card"
            ? "CARD"
            : "QRIS";

  const { platformFee: baseFee } = calculateMor(safeFloor, feeRatePercent, fixedFeeIdr);
  const baseGateway = estimateGatewayFee(safeFloor, channelSample, processingFeeIdr);
  if (passGatewayFeeToBuilder) {
    if (safeFloor - baseFee - baseGateway > 0) return safeFloor;
  } else if (baseFee > baseGateway) {
    return safeFloor;
  }

  const rate = Math.max(0.005, Math.min(0.5, feeRatePercent / 100));
  const procWithPpn = Math.round(Math.max(0, processingFeeIdr) * 1.11);
  const fixedGatewayComponent =
    rail === "va" || rail === "retail"
      ? Math.round(9000 * 1.11) + procWithPpn
      : rail === "card"
        ? Math.round(2000 * 1.11)
        : procWithPpn;
  const gatewayVarRate =
    rail === "qris"
      ? 0.007 * 1.11
      : rail === "ewallet"
        ? 0.02 * 1.11
        : rail === "card"
          ? 0.029 * 1.11
          : 0;

  if (passGatewayFeeToBuilder) {
    const keepRate = 1 - rate - gatewayVarRate;
    if (keepRate <= 0) return Math.max(safeFloor, 1_000_000);
    const rawMin = (fixedFeeIdr + fixedGatewayComponent) / keepRate;
    const rounded = Math.ceil((rawMin + 1000) / 1000) * 1000;
    return Math.max(safeFloor, rounded);
  }

  const netSlope = rate - gatewayVarRate;
  if (netSlope <= 0) return Math.max(safeFloor, 1_000_000);
  const rawBreakEven = Math.max(0, fixedGatewayComponent - fixedFeeIdr) / netSlope;
  const rounded = Math.ceil((rawBreakEven + 1000) / 1000) * 1000;
  return Math.max(safeFloor, rounded);
}

const BILLING_PERIOD_DAYS: Record<string, number> = {
  daily: 1,
  weekly: 7,
  monthly: 30,
  every_3_months: 90,
  every_6_months: 180,
  yearly: 365,
};

/**
 * Menentukan masa berlaku lisensi (hari) secara konsisten dari billingPeriod produk
 * subscription atau deliveryConfig.licenseKey.expiresInDays.
 */
export function resolveAppGrantDays(
  app:
    | {
        pricingType?: string | null;
        billingPeriod?: string | null;
        deliveryConfig?: { licenseKey?: { expiresInDays?: number } } | null;
      }
    | null
    | undefined,
  fallbackDays = 365
): number {
  const configuredDays = app?.deliveryConfig?.licenseKey?.expiresInDays;
  const periodRaw = String(app?.billingPeriod || "")
    .trim()
    .toLowerCase();

  let periodDays: number | undefined;
  if (periodRaw && BILLING_PERIOD_DAYS[periodRaw]) {
    periodDays = BILLING_PERIOD_DAYS[periodRaw];
  } else if (periodRaw.startsWith("custom_")) {
    const parsed = Number(periodRaw.slice(7));
    if (Number.isFinite(parsed) && parsed > 0) periodDays = Math.round(parsed);
  }

  if (app?.pricingType === "subscription" && periodDays) {
    // Jika builder tidak mengubah expiresInDays dari default 365 namun memilih siklus selain tahunan,
    // gunakan durasi siklus penagihan agar pembeli mingguan/bulanan tidak mendapat akses 1 tahun.
    if (
      typeof configuredDays === "number" &&
      configuredDays > 0 &&
      (configuredDays !== 365 || periodRaw === "yearly")
    ) {
      return configuredDays;
    }
    return periodDays;
  }

  if (typeof configuredDays === "number" && configuredDays > 0) {
    return configuredDays;
  }
  return fallbackDays > 0 ? fallbackDays : 365;
}

export type PublicPaymentRail = "qris" | "va" | "ewallet" | "card" | "retail";

export interface PublicPaymentRailInfo {
  paymentRail: PublicPaymentRail;
  vaBank?: string;
  retailOutlet?: string;
  ewalletChannel?: string;
  actionUrl?: string;
}

const KNOWN_VA_BANKS = new Set([
  "BCA",
  "BNI",
  "BRI",
  "MANDIRI",
  "PERMATA",
  "CIMB",
  "BSI",
  "BJB",
  "SAHABAT_SAMPOERNA",
  "BSS",
]);

const KNOWN_RETAILS = new Set(["ALFAMART", "INDOMARET", "RETAIL", "OVER_THE_COUNTER"]);

const KNOWN_EWALLETS = new Set([
  "OVO",
  "DANA",
  "SHOPEEPAY",
  "LINKAJA",
  "GOPAY",
  "ASTRAPAY",
  "EWALLET",
]);

/**
 * Menurunkan jenis rail pembayaran & detail kanal dari label paymentChannel tersimpan
 * sehingga frontend dapat memulihkan layar QRIS/VA/Retail/E-Wallet secara akurat saat reload.
 */
export function resolvePublicPaymentRailInfo(
  channel?: string | null,
  invoiceUrl?: string | null
): PublicPaymentRailInfo {
  const ch = (channel || "").trim().toUpperCase();

  if (ch === "QRIS" || ch.includes("QR")) {
    return { paymentRail: "qris" };
  }

  if (ch.startsWith("VA_") || ch.endsWith("_VA") || KNOWN_VA_BANKS.has(ch)) {
    const vaBank = ch.replace(/^VA_/, "").replace(/_VA$/, "");
    return { paymentRail: "va", vaBank: vaBank || undefined };
  }

  if (KNOWN_RETAILS.has(ch)) {
    const retailOutlet = ch === "RETAIL" || ch === "OVER_THE_COUNTER" ? undefined : ch;
    return { paymentRail: "retail", retailOutlet };
  }

  if (KNOWN_EWALLETS.has(ch)) {
    const ewalletChannel = ch === "EWALLET" ? undefined : ch;
    const isInternalHostedPayUrl = Boolean(
      invoiceUrl && /\/pay\/[^?]+\?externalId=/.test(invoiceUrl)
    );
    return {
      paymentRail: "ewallet",
      ewalletChannel,
      actionUrl: invoiceUrl && !isInternalHostedPayUrl ? invoiceUrl : undefined,
    };
  }

  if (ch === "CARD" || ch === "CREDIT_CARD") {
    return { paymentRail: "card" };
  }

  return { paymentRail: "qris" };
}

export interface PublicDeliveryPayload {
  licenseKeyEnabled: boolean;
  fileDownload?: { enabled?: boolean; title?: string; fileUrl?: string; fileName?: string };
  privateNote?: { enabled?: boolean; title?: string; note?: string };
  apiAccess?: {
    enabled?: boolean;
    endpointUrl?: string;
    instruction?: string;
    apiKey?: string;
  };
  redirectUrl?: string;
}

/**
 * Menyusun payload delivery pasca-pembayaran secara konsisten (hanya menyertakan
 * fitur delivery yang aktif/enabled pada konfigurasi aplikasi).
 */
export function buildPublicDeliveryPayload(
  app:
    | {
        redirectUrl?: string | null;
        deliveryConfig?: {
          licenseKey?: { enabled?: boolean };
          fileDownload?: { enabled?: boolean; title?: string; fileUrl?: string; fileName?: string };
          privateNote?: { enabled?: boolean; title?: string; note?: string };
          apiAccess?: { enabled?: boolean; endpointUrl?: string; instruction?: string };
        } | null;
      }
    | null
    | undefined,
  redirectUrlOverride?: string,
  apiKey?: string
): PublicDeliveryPayload {
  const dc = app?.deliveryConfig;
  return {
    licenseKeyEnabled: dc?.licenseKey?.enabled !== false,
    fileDownload: dc?.fileDownload?.enabled ? dc.fileDownload : undefined,
    privateNote: dc?.privateNote?.enabled ? dc.privateNote : undefined,
    apiAccess: dc?.apiAccess?.enabled
      ? {
          enabled: true,
          endpointUrl: dc.apiAccess.endpointUrl,
          instruction: dc.apiAccess.instruction,
          apiKey,
        }
      : undefined,
    redirectUrl: redirectUrlOverride || app?.redirectUrl || undefined,
  };
}
