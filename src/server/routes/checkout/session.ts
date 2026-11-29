import { db } from "../../db";
import { apps, transactions, licenses, builders, licenseActivations } from "../../db/schema";
import { platformSettings } from "../../db/schema/settings";
import { eq, and, inArray } from "drizzle-orm";
import { getClientIp } from "../../lib/ip";
import { logger } from "../../lib/logger";
import { XenditService } from "../../services/payments/xendit";
import { getActivePaymentGateway } from "../../services/payments/paymentGateway";
import { getPaymentGateway as getGatewayAdapter } from "../../services/payments/gateways";
import {
  gatewaySupportsRail,
  getGatewayDescriptor as gatewayDescriptor,
  normalizeGatewayId,
  resolveGatewayForRail,
  type GatewayId,
} from "../../services/payments/gateways/registry";
import { CouponService } from "../../services/monetization/coupon";
import { LicenseService } from "../../services/licensing/license";
import { EmailService } from "../../services/notifications/email";
import { config as checkoutConfig, resolveRequestOrigin } from "../../config";
import { enforceRateLimitAsync } from "../../services/security/rateLimiter";
import { handleFreeClaimCheckout, handleFreeTrialCheckout } from "./freeTrial";
import { createPollTicket, verifyPollTicket } from "../../utils/pollTicket";
import {
  calculateMor,
  estimateGatewayFee,
  resolveAppGrantDays,
  resolveMinPayableForRail,
} from "../../utils/payment";
import { resolveMorPricingPolicy } from "../../services/payments/mor";
import { resolveCurrentBuilder } from "../apps/builder";
import { randomBytes } from "crypto";
import QRCode from "qrcode";

const DEFAULT_PRICE = checkoutConfig.defaultPrice;

const formatIdr = (value: number) =>
  new Intl.NumberFormat("id-ID", { style: "currency", currency: "IDR" }).format(value);

export interface CreateSessionBody {
  appId?: string;
  appSlug?: string;
  slug?: string;
  paymentGateway?: string;
  demoMode?: boolean;
  scenario?: "API" | "REDIRECT";
  paymentRail?: "qris" | "va" | "ewallet" | "card" | "retail" | "";
  preferredPaymentChannel?: string;
  vaBank?: string;
  bank?: string;
  ewalletChannel?: string;
  ewalletPhone?: string;
  retailOutlet?: string;
  amount?: number;
  customAmount?: number;
  customerEmail?: string;
  buyerEmail?: string;
  grantDays?: number;
  redirectUrl?: string;
  couponCode?: string;
  startTrial?: boolean;
  isTrial?: boolean;
  hwid?: string;
  hardwareId?: string;
  deviceFingerprint?: string;
  deviceId?: string;
  customerName?: string;
  paymentChannel?: string;
  name?: string;
  deviceName?: string;
  metadata?: Record<string, any>;
}

export interface CreateSessionContext {
  request?: Request | any;
  body: CreateSessionBody;
  set?: { status?: number | string; headers?: any; [key: string]: any };
  [key: string]: any;
}

/**
 * Menentukan gateway pembayaran:
 * - demoMode -> selalu "sandbox"
 * - body.paymentGateway eksplisit -> hormati permintaan eksplisit (mis. uji ?gateway=xendit di demo/test)
 * - app.mode === "sandbox" -> otomatis "sandbox" agar builder terisolasi penuh
 * - selain itu -> active_payment_gateway platform
 */
export function resolveSelectedGateway(params: {
  demoMode?: boolean;
  explicitGateway?: GatewayId | null;
  isSandboxApp: boolean;
  activePlatformPg: GatewayId;
}): GatewayId {
  if (params.demoMode) return "sandbox";
  if (params.explicitGateway) return params.explicitGateway;
  if (params.isSandboxApp) return "sandbox";
  return params.activePlatformPg;
}

/**
 * Guard produksi: aplikasi mode "live" tidak boleh diproses memakai kredensial
 * Xendit Development/Sandbox kecuali diizinkan eksplisit untuk testing.
 */
export async function ensureLiveGatewaySafe(
  isSandboxApp: boolean,
  selectedGateway: GatewayId,
  isProd = checkoutConfig.isProd
): Promise<{ ok: true } | { ok: false; status: number; error: string; errorCode: string }> {
  if (
    !isSandboxApp &&
    selectedGateway === "xendit" &&
    isProd &&
    process.env.ALLOW_SANDBOX_XENDIT_FOR_LIVE !== "true"
  ) {
    const xenditAdapter = getGatewayAdapter("xendit") as {
      isSandboxConfigured?: () => Promise<boolean>;
    };
    if (xenditAdapter.isSandboxConfigured && (await xenditAdapter.isSandboxConfigured())) {
      return {
        ok: false,
        status: 503,
        error:
          "Gateway pembayaran platform masih berjalan pada mode Sandbox. Aplikasi live tidak dapat menerima transaksi sandbox.",
        errorCode: "PAYMENT_GATEWAY_IN_SANDBOX_MODE",
      };
    }
  }
  return { ok: true };
}

function resolveSavedChannelLabel(params: {
  orderPaymentRail?: string;
  vaBank?: string;
  selectedBank: string;
  retailOutlet?: string;
  ewalletChannel?: string;
  qrChannelLabel?: string;
}): string {
  if (params.orderPaymentRail === "va") {
    return `VA_${params.vaBank || params.selectedBank}`;
  }
  if (params.orderPaymentRail === "qris") {
    return params.qrChannelLabel ?? "QRIS";
  }
  if (params.orderPaymentRail === "card") return "CARD";
  if (params.orderPaymentRail === "retail") {
    return (params.retailOutlet || "RETAIL").toUpperCase();
  }
  if (params.orderPaymentRail === "ewallet") {
    return (params.ewalletChannel || "EWALLET").toUpperCase();
  }
  return "TERTAUT_PAY";
}

function formatCheckoutCatchError(err: any): string {
  const msg = err?.message || "";
  if (
    msg.includes("Nomor HP OVO") ||
    msg.includes("Pembayaran kartu kredit/debit belum tersedia") ||
    msg.includes("tidak didukung")
  ) {
    return msg;
  }
  if (
    err?.errorCode === "UNAUTHORIZED_SENDER_IP" ||
    err?.errorMessage?.includes("IP Allowlist") ||
    msg.includes("IP Allowlist") ||
    msg.includes("UNAUTHORIZED_SENDER_IP") ||
    msg.includes("XENDIT_SECRET_KEY") ||
    (msg.includes("Xendit") && msg.includes("belum dikonfigurasi"))
  ) {
    // Jangan bocorkan kredensial, IP allowlist, atau URL dashboard vendor ke klien publik.
    return "Layanan pembayaran sedang mengalami gangguan konfigurasi sementara. Silakan coba lagi atau hubungi dukungan Tertaut.";
  }
  if (msg.toLowerCase().includes("timeout")) {
    return "Layanan pembayaran tidak merespons tepat waktu. Silakan coba lagi beberapa saat.";
  }
  return "Terjadi kesalahan internal saat membuat sesi checkout. Silakan coba lagi.";
}

/**
 * Pemicu Dynamic & Headless Checkout Link
 */
export async function handleCreateSession({ request, body, set = {} }: CreateSessionContext) {
  try {
    // BUG-6: batasi pembuatan sesi per IP agar endpoint publik ini tidak bisa
    // dipakai untuk brute-force / spam invoice.
    const rl = await enforceRateLimitAsync(request, "checkout:session", 60, 60_000);
    if (!rl.allowed) {
      set.status = 429;
      return { success: false, error: "Terlalu banyak permintaan. Coba lagi sebentar lagi." };
    }

    const requestOrigin = resolveRequestOrigin(request);
    const {
      appId,
      appSlug,
      slug,
      amount,
      customAmount,
      customerEmail,
      buyerEmail,
      grantDays: clientGrantDays,
      redirectUrl,
      couponCode,
      paymentRail,
      preferredPaymentChannel,
      scenario,
      demoMode,
      vaBank,
      bank,
      ewalletChannel,
      ewalletPhone,
      retailOutlet,
      customerName,
      metadata,
      paymentChannel: rawPaymentChannel,
    } = body;

    // Normalisasi paymentChannel ke uppercase untuk konsistensi dengan index parsial DB
    const paymentChannel = String(rawPaymentChannel || "")
      .trim()
      .toUpperCase();

    // B8: Dukung preferredPaymentChannel (dari PayView) maupun paymentRail secara konsisten
    const selectedRail = (paymentRail || preferredPaymentChannel || "") as
      "qris" | "va" | "ewallet" | "card" | "retail" | "";
    const selectedBank = (vaBank || bank || "MANDIRI").toUpperCase();

    // Baca preferensi mode checkout dari platformSettings (Super Admin Panel)
    const checkoutModeRow = await db.query.platformSettings.findFirst({
      where: eq(platformSettings.key, "checkout_mode"),
    });
    const isHostedMode = checkoutModeRow?.value === "hosted";

    const targetIdentifier = appId || appSlug || slug;
    if (!targetIdentifier) {
      set.status = 400;
      return { error: "appId atau appSlug wajib disertakan" };
    }

    // Cari aplikasi berdasarkan ID atau Slug
    let app = await db.query.apps.findFirst({
      where: eq(apps.id, targetIdentifier),
    });

    if (!app) {
      app = await db.query.apps.findFirst({
        where: eq(apps.slug, targetIdentifier),
      });
    }

    if (!app) {
      try {
        const { DEMO_APPS, ensureDemoData } = await import("../../db/ensureDemo");
        const isDemo = DEMO_APPS.some(
          (d) => d.id === targetIdentifier || d.slug === targetIdentifier
        );
        if (isDemo) {
          await ensureDemoData();
          app = await db.query.apps.findFirst({
            where: eq(apps.id, targetIdentifier),
          });
          if (!app) {
            app = await db.query.apps.findFirst({
              where: eq(apps.slug, targetIdentifier),
            });
          }
        }
      } catch {}
    }

    if (!app) {
      set.status = 404;
      return { error: `Produk / Aplikasi "${targetIdentifier}" tidak ditemukan` };
    }

    if (app.isSuspended) {
      set.status = 403;
      return {
        success: false,
        error:
          "Aplikasi ini sedang dinonaktifkan sementara oleh platform. Transaksi tidak dapat diproses.",
        errorCode: "APP_SUSPENDED",
      };
    }

    const builder = await db.query.builders.findFirst({
      where: eq(builders.id, app.builderId),
    });
    if (builder?.isSuspended) {
      set.status = 403;
      return {
        success: false,
        error: "Akun builder aplikasi ini sedang dibekukan sementara oleh platform.",
        errorCode: "BUILDER_SUSPENDED",
      };
    }

    const isSandboxApp = app.mode === "sandbox";
    const email = (buyerEmail || customerEmail || "").trim().toLowerCase();
    if (!email || !email.includes("@")) {
      set.status = 400;
      return { error: "Email pembeli tidak valid" };
    }

    const rawHwid = String(
      body.hwid ||
        body.hardwareId ||
        body.deviceFingerprint ||
        body.deviceId ||
        (typeof body.metadata === "object" && body.metadata !== null
          ? body.metadata.hwid || body.metadata.hardwareId || body.metadata.deviceFingerprint
          : "") ||
        ""
    ).trim();

    const clientIp = getClientIp(request) || "127.0.0.1";

    // P1 & P2: Eksekusi Free Trial jika diminta dan produk memiliki trialPeriodDays > 0 (tidak butuh gateway pembayaran)
    const isTrialRequested = Boolean(
      body.startTrial ||
      body.isTrial ||
      String(body.paymentChannel || "")
        .trim()
        .toUpperCase() === "FREE_TRIAL"
    );
    if (isTrialRequested && (app.trialPeriodDays ?? 0) > 0) {
      return await handleFreeTrialCheckout({
        app,
        builder,
        email,
        rawHwid,
        clientIp,
        body,
        set,
        requestOrigin,
        redirectUrl,
        metadata,
      });
    }

    // Cek otentikasi S2S via Secret API Key builder atau sesi dashboard pemilik/admin
    const reqHeaders: any = request?.headers;
    const authHeader =
      (typeof reqHeaders?.get === "function"
        ? reqHeaders.get("authorization") || reqHeaders.get("x-api-key")
        : reqHeaders?.authorization || reqHeaders?.["x-api-key"]) || "";
    const bearerKey = authHeader.startsWith("Bearer ")
      ? authHeader.slice(7).trim()
      : authHeader.trim();
    const isS2SAuth = Boolean(builder?.secretApiKey && bearerKey === builder.secretApiKey);
    let isDashboardOwner = false;
    if (
      !isS2SAuth &&
      reqHeaders &&
      typeof reqHeaders.get === "function" &&
      (reqHeaders.get("cookie") || reqHeaders.get("authorization"))
    ) {
      try {
        const { builder: sessionBuilder, isAdmin } = await resolveCurrentBuilder(reqHeaders);
        isDashboardOwner = Boolean(
          isAdmin || (sessionBuilder && sessionBuilder.id === app.builderId)
        );
      } catch {}
    }
    const isTrustedCaller = isS2SAuth || isDashboardOwner;

    // B2: grantDays ditentukan oleh konfigurasi produk & siklus penagihan;
    // pemanggil terpercaya (S2S / dashboard builder pemilik) dapat menimpa bila eksplisit disertakan.
    const grantDays =
      isTrustedCaller && typeof clientGrantDays === "number" && clientGrantDays > 0
        ? Math.round(clientGrantDays)
        : resolveAppGrantDays(app, 365);

    // B1: Harga resmi aplikasi atau nominal dinamis dari backend S2S / dashboard builder
    const appPrice = app.targetPrice ?? 0;
    const requestedAmount = customAmount ?? amount ?? null;

    // Produk gratis (pricingType === "free" dan targetPrice <= 0) diklaim langsung tanpa gateway pembayaran
    if (!isS2SAuth && app.pricingType === "free" && appPrice <= 0) {
      return await handleFreeClaimCheckout({
        app,
        builder,
        email,
        rawHwid,
        clientIp,
        body,
        set,
        requestOrigin,
        redirectUrl,
        metadata,
        grantDays,
      });
    }

    if (!isTrustedCaller && app.pricingType !== "free" && appPrice <= 0) {
      set.status = 401;
      return {
        success: false,
        error: "Checkout dengan nominal dinamis memerlukan secret API key builder",
        errorCode: "S2S_REQUIRED",
      };
    }

    // List price sebelum diskon:
    let listPrice: number;
    if (isTrustedCaller) {
      // Hanya backend builder terautentikasi / pemilik dashboard yang berwenang menentukan nominal dinamis.
      listPrice =
        typeof requestedAmount === "number" && requestedAmount > 0
          ? requestedAmount
          : appPrice > 0
            ? appPrice
            : DEFAULT_PRICE;
    } else {
      listPrice =
        appPrice > 0
          ? Math.max(
              requestedAmount && requestedAmount >= appPrice ? requestedAmount : appPrice,
              appPrice
            )
          : (requestedAmount ?? DEFAULT_PRICE);
    }

    // 1. Validasi & hitung diskon kupon (jika ada)
    let coupon: Awaited<ReturnType<typeof CouponService.validate>>["coupon"] = undefined;
    let discountAmount = 0;
    let discountPercent = 0;
    if (couponCode) {
      const couponResult = await CouponService.validate(couponCode, app.id, listPrice);
      if (!couponResult.valid) {
        set.status = 400;
        return {
          error: couponResult.message || "Kupon tidak valid.",
          errorCode: couponResult.errorCode,
        };
      }
      coupon = couponResult.coupon;
      discountAmount = couponResult.discountAmount || 0;
      discountPercent = couponResult.discountPercent || 0;
    }

    // Public checkout cannot underpay the product price without a valid coupon.
    if (!isS2SAuth && appPrice > 0 && requestedAmount !== null && requestedAmount < appPrice) {
      const expectedPayable = Math.max(0, listPrice - discountAmount);
      // Jika requestedAmount tidak cocok dengan harga diskon kupon yang sah
      if (!coupon || requestedAmount !== expectedPayable) {
        set.status = 400;
        return {
          error: `Nominal pembayaran tidak valid. Harga resmi "${app.name}" adalah ${formatIdr(appPrice)}.`,
        };
      }
    }

    // 2. Nominal yang benar-benar dibayar setelah diskon
    const payableAmount = Math.max(0, listPrice - discountAmount);
    if (payableAmount <= 0) {
      set.status = 400;
      return {
        error: `Diskon kupon ${discountPercent}% membuat total pembayaran menjadi nol. Gunakan kupon dengan diskon lebih rendah atau hubungi developer aplikasi.`,
      };
    }

    const activePlatformPg = await getActivePaymentGateway();
    if (body.paymentGateway && !normalizeGatewayId(body.paymentGateway)) {
      set.status = 400;
      return { success: false, error: "Gateway pembayaran tidak didukung." };
    }
    const explicitGateway = normalizeGatewayId(body.paymentGateway);
    let selectedGateway: GatewayId = resolveSelectedGateway({
      demoMode,
      explicitGateway,
      isSandboxApp,
      activePlatformPg: activePlatformPg as GatewayId,
    });

    if (!isSandboxApp && (demoMode || selectedGateway === "sandbox")) {
      set.status = 403;
      return {
        success: false,
        error: "Simulasi hanya tersedia untuk aplikasi sandbox",
        errorCode: "SANDBOX_NOT_ALLOWED",
      };
    }

    const railCtx = {
      rail: selectedRail,
      ewalletChannel: ewalletChannel ?? undefined,
      bankCode: vaBank || bank || undefined,
    };
    if (!gatewaySupportsRail(selectedGateway, railCtx)) {
      const alternative = resolveGatewayForRail(railCtx);
      if (alternative && alternative !== selectedGateway) {
        selectedGateway = alternative;
      }
    }

    const liveSafe = await ensureLiveGatewaySafe(isSandboxApp, selectedGateway);
    if (!liveSafe.ok) {
      set.status = liveSafe.status;
      return {
        success: false,
        error: liveSafe.error,
        errorCode: liveSafe.errorCode,
      };
    }

    // Hosted Checkout Tertaut: builder membuat sesi tanpa memilih paymentRail -> arahkan ke /pay/:slug
    // Custom UI Checkout: builder menyertakan paymentRail / channel spesifik -> langsung buat instruksi bayar via API
    // Permintaan eksplisit `paymentGateway` tanpa `scenario: "REDIRECT"` tetap langsung mengeksekusi gateway adapter.
    const isCustomApiFlow = Boolean(
      demoMode || selectedRail || (paymentChannel && paymentChannel !== "TERTAUT_PAY")
    );
    const shouldDeferHostedSelection =
      !isCustomApiFlow &&
      (scenario === "REDIRECT" || (!explicitGateway && (isHostedMode || !scenario)));

    const defaultScenario = isHostedMode ? "REDIRECT" : selectedRail ? "API" : "REDIRECT";
    const selectedScenario =
      demoMode || selectedGateway === "sandbox" || isSandboxApp
        ? "API"
        : isHostedMode
          ? "REDIRECT"
          : scenario || defaultScenario;

    // Pilihan Adapter:
    // Gunakan gateway adapter terpilih. Jika gateway adalah "sandbox", transaksi 100%
    // terisolasi secara internal dan tidak menembak vendor PG produksi riil.
    const effectiveGatewayId = selectedGateway;
    const gatewayAdapter = getGatewayAdapter(effectiveGatewayId);

    // Hitung Merchant of Record fee (dari platform_settings) & net atas nominal yang dibayar
    const morPolicy = await resolveMorPricingPolicy();
    if (
      !isSandboxApp &&
      effectiveGatewayId === "xendit" &&
      payableAmount < morPolicy.minPaidCheckoutAmount
    ) {
      set.status = 400;
      return {
        success: false,
        error: `Nominal pembayaran minimum adalah ${formatIdr(morPolicy.minPaidCheckoutAmount)}.`,
        errorCode: "AMOUNT_BELOW_MINIMUM",
      };
    }

    const {
      grossAmount,
      platformFee,
      netAmount: baseNetAmount,
    } = morPolicy.fixedFeeIdr > 0
      ? calculateMor(payableAmount, morPolicy.feePercent, morPolicy.fixedFeeIdr)
      : gatewayAdapter.calculateMor(payableAmount, morPolicy.feePercent);

    const resolvedBank = (
      vaBank ||
      bank ||
      gatewayDescriptor(effectiveGatewayId)?.defaultVaBank ||
      "MANDIRI"
    ).toUpperCase();

    // Guard sebelum klaim kupon / memanggil Xendit:
    // Jika passGatewayFeeToBuilder aktif, biaya Xendit ditanggung builder -> pastikan net builder > 0.
    if (
      !isSandboxApp &&
      effectiveGatewayId === "xendit" &&
      !shouldDeferHostedSelection &&
      selectedRail
    ) {
      const previewChannel = resolveSavedChannelLabel({
        orderPaymentRail: selectedRail,
        vaBank: resolvedBank,
        selectedBank,
        retailOutlet,
        ewalletChannel,
        qrChannelLabel: gatewayDescriptor(effectiveGatewayId)?.qrChannelLabel,
      });
      const previewGatewayFee = estimateGatewayFee(
        grossAmount,
        previewChannel,
        morPolicy.processingFeeIdr
      );
      const isUneconomical = morPolicy.passGatewayFeeToBuilder
        ? grossAmount - platformFee - previewGatewayFee <= 0
        : previewGatewayFee >= platformFee;
      if (isUneconomical) {
        const minForRail = resolveMinPayableForRail(
          selectedRail as "qris" | "va" | "ewallet" | "retail" | "card",
          morPolicy.feePercent,
          morPolicy.fixedFeeIdr,
          morPolicy.processingFeeIdr,
          morPolicy.minPaidCheckoutAmount,
          morPolicy.passGatewayFeeToBuilder
        );
        set.status = 400;
        return {
          success: false,
          error: `Metode pembayaran ${selectedRail.toUpperCase()} hanya tersedia untuk pembayaran minimal ${formatIdr(minForRail)}. Silakan gunakan QRIS atau metode lain.`,
          errorCode: "CHANNEL_NOT_ECONOMICAL",
        };
      }
    }

    // 3. Klaim kuota kupon ATOMIK SEBELUM membuat order di payment gateway (P0 Race Condition Fix).
    // Ini menutup race window: jika 2 buyer paralel memperebutkan 1 sisa kuota,
    // buyer kedua langsung ditolak tanpa sempat membuat invoice terdiskon liar di payment gateway.
    let couponClaimed = false;
    if (coupon) {
      couponClaimed = await CouponService.redeem(coupon.id);
      if (!couponClaimed) {
        set.status = 400;
        return {
          success: false,
          error: "Kuota penebusan kupon telah habis. Transaksi tidak dibuat.",
          errorCode: "COUPON_EXHAUSTED",
        };
      }
    }

    const gatewayDescriptorForTx = gatewayDescriptor(effectiveGatewayId);
    const txId = `tx_${randomBytes(8).toString("hex")}`;
    const externalId = `tt_${randomBytes(8).toString("hex")}`;

    // Path finish diambil dari registry
    const finishPath = gatewayDescriptor(effectiveGatewayId)?.finishPath ?? "/checkout/success";
    const pollTicket = createPollTicket(txId);
    const finishRedirectUrl = `${requestOrigin}${finishPath}?externalId=${externalId}&ticket=${encodeURIComponent(pollTicket)}`;
    const hostedPayUrl = `${requestOrigin}/pay/${app.slug || targetIdentifier}?externalId=${externalId}&ticket=${encodeURIComponent(pollTicket)}&email=${encodeURIComponent(email)}&amount=${grossAmount}`;

    let orderResult: Awaited<ReturnType<typeof gatewayAdapter.createOrder>> | null = null;
    let newTx: typeof transactions.$inferSelect;
    let invoiceUrl: string;
    let expiryDate: string | undefined;
    let netAmount = baseNetAmount;

    try {
      if (shouldDeferHostedSelection) {
        // Sesi Hosted Checkout Tertaut: tunda pemilihan QRIS/VA/E-Wallet hingga pembeli membukanya di /pay/:slug
        invoiceUrl = hostedPayUrl;
        expiryDate = new Date(Date.now() + 24 * 60 * 60 * 1000).toISOString();
      } else {
        orderResult = await gatewayAdapter.createOrder({
          externalId,
          appSlug: app.slug || targetIdentifier,
          amount: grossAmount,
          payerEmail: email,
          customerName: customerName || body.name || undefined,
          description: `Lisensi ${app.name} (${grantDays} hari)`,
          returnUrl: redirectUrl || app.redirectUrl || undefined,
          finishRedirectUrl,
          demoMode,
          scenario: selectedScenario,
          paymentRail:
            selectedScenario === "API"
              ? selectedRail || undefined
              : isHostedMode
                ? undefined
                : selectedRail || undefined,
          vaBank: resolvedBank,
          ewalletChannel,
          ewalletPhone,
          retailOutlet,
        });

        invoiceUrl =
          effectiveGatewayId === "sandbox" || selectedScenario === "API"
            ? orderResult.actionUrl || hostedPayUrl
            : orderResult.checkoutUrl;
        expiryDate = orderResult.expiryDate;
      }

      const invoiceId = orderResult?.orderId ?? null;
      const savedChannel = resolveSavedChannelLabel({
        orderPaymentRail: orderResult?.paymentRail,
        vaBank: orderResult?.vaBank,
        selectedBank,
        retailOutlet: orderResult?.retailOutlet || retailOutlet,
        ewalletChannel,
        qrChannelLabel: gatewayDescriptorForTx?.qrChannelLabel,
      });
      const estimatedGatewayFee =
        effectiveGatewayId === "sandbox" || shouldDeferHostedSelection
          ? 0
          : estimateGatewayFee(grossAmount, savedChannel, morPolicy.processingFeeIdr);
      netAmount =
        !isSandboxApp &&
        effectiveGatewayId === "xendit" &&
        !shouldDeferHostedSelection &&
        morPolicy.passGatewayFeeToBuilder
          ? Math.max(0, grossAmount - platformFee - estimatedGatewayFee)
          : baseNetAmount;

      // Simpan transaksi di database
      [newTx] = await db
        .insert(transactions)
        .values({
          id: txId,
          appId: app.id,
          builderId: app.builderId,
          mode: app.mode,
          paymentCode: orderResult?.paymentCode || null,
          qrDataUrl: orderResult?.qrDataUrl || null,
          paymentExpiresAt: expiryDate ? new Date(expiryDate) : null,
          paymentProvider: effectiveGatewayId,
          providerReferenceId: invoiceId,
          xenditInvoiceId: invoiceId,
          xenditExternalId: externalId,
          xenditInvoiceUrl: invoiceUrl,
          customerEmail: email,
          customerName: customerName || body.name || null,
          metadata: metadata || null,
          grossAmount,
          platformFee,
          netAmount,
          estimatedGatewayFee,
          paymentChannel: savedChannel,
          couponCode: coupon?.code || null,
          discountAmount,
          paymentStatus: "PENDING",
          disbursementStatus: "PENDING",
          grantDays,
        })
        .returning();
    } catch (err) {
      if (coupon && couponClaimed) {
        await CouponService.rollback(coupon.id, app.id).catch(() => {});
      }
      throw err;
    }

    const checkoutFlow = shouldDeferHostedSelection ? "hosted" : "custom";
    const resolvedMode = isSandboxApp ? "sandbox" : "live";

    return {
      success: true,
      data: {
        sessionId: newTx.id,
        snapToken: newTx.id,
        ticket: pollTicket,
        paymentGateway: selectedGateway,
        mode: resolvedMode,
        checkoutFlow,
        needsMethodSelection: shouldDeferHostedSelection,
        checkoutUrl: invoiceUrl,
        actionUrl: orderResult?.actionUrl,
        expiresAt: expiryDate || new Date(Date.now() + 15 * 60 * 1000).toISOString(),
        isSandbox: isSandboxApp,
        scenario:
          orderResult?.scenario ?? (shouldDeferHostedSelection ? "REDIRECT" : selectedScenario),
        paymentRail: orderResult?.paymentRail,
        paymentCode: orderResult?.paymentCode,
        qrDataUrl: orderResult?.qrDataUrl,
        vaBank: orderResult?.vaBank,
        retailOutlet: orderResult?.retailOutlet,
        hostedPayUrl,
      },
      transactionId: newTx.id,
      snapToken: newTx.id,
      ticket: pollTicket,
      mode: resolvedMode,
      checkoutFlow,
      needsMethodSelection: shouldDeferHostedSelection,
      checkoutUrl: invoiceUrl,
      actionUrl: orderResult?.actionUrl,
      hostedPayUrl,
      scenario:
        orderResult?.scenario ?? (shouldDeferHostedSelection ? "REDIRECT" : selectedScenario),
      paymentRail: orderResult?.paymentRail,
      paymentCode: orderResult?.paymentCode,
      qrDataUrl: orderResult?.qrDataUrl,
      vaBank: orderResult?.vaBank,
      retailOutlet: orderResult?.retailOutlet,
      paymentGateway: selectedGateway,
      amount: grossAmount,
      listPrice,
      discountAmount,
      discountPercent,
      grantDays,
      couponCode: coupon?.code,
      message: "Sesi pembayaran berhasil disiapkan",
      platformFee,
      netDisbursementAmount: netAmount,
    };
  } catch (err: any) {
    logger.error("[handleCreateSession Error]", err);
    set.status = 400;
    return {
      success: false,
      error: formatCheckoutCatchError(err),
    };
  }
}

export interface SelectMethodContext {
  params?: { txId?: string };
  request?: Request | any;
  body: {
    ticket: string;
    paymentRail?: "qris" | "va" | "ewallet" | "card" | "retail";
    preferredPaymentChannel?: string;
    paymentChannel?: string;
    vaBank?: string;
    bank?: string;
    ewalletChannel?: string;
    ewalletPhone?: string;
    retailOutlet?: string;
    couponCode?: string;
    removeCoupon?: boolean;
    customerName?: string;
  };
  set?: { status?: number | string; headers?: any; [key: string]: any };
}

/**
 * Mengikat metode pembayaran (QRIS / VA / E-Wallet / Retail) dan opsi kupon
 * pada sesi Hosted Checkout Tertaut (/pay/:slug) tanpa membuat transaksi duplikat.
 */
export async function handleSelectCheckoutMethod({
  params = {},
  request,
  body,
  set = {},
}: SelectMethodContext) {
  try {
    const rl = await enforceRateLimitAsync(request, "checkout:select-method", 60, 60_000);
    if (!rl.allowed) {
      set.status = 429;
      return { success: false, error: "Terlalu banyak permintaan. Coba lagi sebentar lagi." };
    }

    const txIdParam = (params.txId || "").trim();
    if (!txIdParam) {
      set.status = 400;
      return { success: false, error: "txId parameter wajib disertakan" };
    }

    const existingTx = await db.query.transactions.findFirst({
      where: txIdParam.startsWith("tt_")
        ? eq(transactions.xenditExternalId, txIdParam)
        : eq(transactions.id, txIdParam),
    });
    if (!existingTx) {
      set.status = 404;
      return { success: false, error: "Sesi transaksi tidak ditemukan." };
    }

    if (!verifyPollTicket(existingTx.id, body.ticket)) {
      set.status = 403;
      return { success: false, error: "Ticket transaksi tidak valid." };
    }

    if (existingTx.paymentStatus !== "PENDING") {
      set.status = 409;
      return {
        success: false,
        error: `Transaksi sudah berstatus ${existingTx.paymentStatus}.`,
        paymentStatus: existingTx.paymentStatus,
      };
    }

    const selectedRail = (body.paymentRail || body.preferredPaymentChannel || "") as
      "qris" | "va" | "ewallet" | "card" | "retail" | "";
    if (!selectedRail) {
      set.status = 400;
      return { success: false, error: "Metode pembayaran (paymentRail) wajib dipilih." };
    }

    const app = await db.query.apps.findFirst({ where: eq(apps.id, existingTx.appId) });
    if (!app || app.isSuspended) {
      set.status = 403;
      return { success: false, error: "Aplikasi tidak tersedia." };
    }

    const isSandboxApp = app.mode === "sandbox" || existingTx.mode === "sandbox";
    const selectedBank = (body.vaBank || body.bank || "MANDIRI").toUpperCase();

    let effectiveGatewayId =
      normalizeGatewayId(existingTx.paymentProvider) ?? (isSandboxApp ? "sandbox" : "xendit");
    if (!isSandboxApp && effectiveGatewayId === "sandbox") {
      set.status = 403;
      return {
        success: false,
        error: "Simulasi hanya tersedia untuk aplikasi sandbox",
        errorCode: "SANDBOX_NOT_ALLOWED",
      };
    }

    const railCtx = {
      rail: selectedRail,
      ewalletChannel: body.ewalletChannel ?? undefined,
      bankCode: body.vaBank || body.bank || undefined,
    };
    if (!gatewaySupportsRail(effectiveGatewayId, railCtx)) {
      const alt = resolveGatewayForRail(railCtx);
      if (alt) effectiveGatewayId = alt;
    }

    const liveSafe = await ensureLiveGatewaySafe(isSandboxApp, effectiveGatewayId);
    if (!liveSafe.ok) {
      set.status = liveSafe.status;
      return {
        success: false,
        error: liveSafe.error,
        errorCode: liveSafe.errorCode,
      };
    }

    const gatewayAdapter = getGatewayAdapter(effectiveGatewayId);
    const listPrice = existingTx.grossAmount + (existingTx.discountAmount || 0);

    let appliedCouponCode = existingTx.couponCode;
    let discountAmount = existingTx.discountAmount || 0;
    let discountPercent = 0;
    let newlyRedeemedCouponId: string | null = null;
    const previousCouponCode = existingTx.couponCode;
    const isRemovingCoupon = Boolean(
      previousCouponCode && (body.removeCoupon === true || body.couponCode === "")
    );

    if (isRemovingCoupon) {
      appliedCouponCode = null;
      discountAmount = 0;
      discountPercent = 0;
    } else if (body.couponCode) {
      const normalizedReqCoupon = body.couponCode.trim().toUpperCase();
      if (normalizedReqCoupon !== (previousCouponCode || "").toUpperCase()) {
        const couponResult = await CouponService.validate(normalizedReqCoupon, app.id, listPrice);
        if (!couponResult.valid || !couponResult.coupon) {
          set.status = 400;
          return {
            success: false,
            error: couponResult.message || "Kupon tidak valid.",
            errorCode: couponResult.errorCode,
          };
        }
        const couponPayable = Math.max(0, listPrice - (couponResult.discountAmount || 0));
        if (couponPayable <= 0) {
          set.status = 400;
          return {
            success: false,
            error: `Diskon kupon ${couponResult.discountPercent}% membuat total pembayaran menjadi nol.`,
          };
        }
        const claimed = await CouponService.redeem(couponResult.coupon.id);
        if (!claimed) {
          set.status = 400;
          return {
            success: false,
            error: "Kuota penebusan kupon telah habis.",
            errorCode: "COUPON_EXHAUSTED",
          };
        }
        newlyRedeemedCouponId = couponResult.coupon.id;
        appliedCouponCode = couponResult.coupon.code;
        discountAmount = couponResult.discountAmount || 0;
        discountPercent = couponResult.discountPercent || 0;
      }
    }

    const payableAmount = Math.max(0, listPrice - discountAmount);
    const morPolicy = await resolveMorPricingPolicy();
    if (
      !isSandboxApp &&
      effectiveGatewayId === "xendit" &&
      payableAmount < morPolicy.minPaidCheckoutAmount
    ) {
      if (newlyRedeemedCouponId) {
        await CouponService.rollback(newlyRedeemedCouponId, app.id).catch(() => {});
      }
      set.status = 400;
      return {
        success: false,
        error: `Nominal pembayaran minimum adalah ${formatIdr(morPolicy.minPaidCheckoutAmount)}.`,
        errorCode: "AMOUNT_BELOW_MINIMUM",
      };
    }

    const {
      grossAmount,
      platformFee,
      netAmount: baseNetAmount,
    } = morPolicy.fixedFeeIdr > 0
      ? calculateMor(payableAmount, morPolicy.feePercent, morPolicy.fixedFeeIdr)
      : gatewayAdapter.calculateMor(payableAmount, morPolicy.feePercent);

    const resolvedBank = (
      body.vaBank ||
      body.bank ||
      gatewayDescriptor(effectiveGatewayId)?.defaultVaBank ||
      "MANDIRI"
    ).toUpperCase();

    if (!isSandboxApp && effectiveGatewayId === "xendit") {
      const previewChannel = resolveSavedChannelLabel({
        orderPaymentRail: selectedRail,
        vaBank: resolvedBank,
        selectedBank,
        retailOutlet: body.retailOutlet,
        ewalletChannel: body.ewalletChannel,
        qrChannelLabel: gatewayDescriptor(effectiveGatewayId)?.qrChannelLabel,
      });
      const previewGatewayFee = estimateGatewayFee(
        grossAmount,
        previewChannel,
        morPolicy.processingFeeIdr
      );
      const isUneconomical = morPolicy.passGatewayFeeToBuilder
        ? grossAmount - platformFee - previewGatewayFee <= 0
        : previewGatewayFee >= platformFee;
      if (isUneconomical) {
        if (newlyRedeemedCouponId) {
          await CouponService.rollback(newlyRedeemedCouponId, app.id).catch(() => {});
        }
        const minForRail = resolveMinPayableForRail(
          selectedRail as "qris" | "va" | "ewallet" | "retail" | "card",
          morPolicy.feePercent,
          morPolicy.fixedFeeIdr,
          morPolicy.processingFeeIdr,
          morPolicy.minPaidCheckoutAmount,
          morPolicy.passGatewayFeeToBuilder
        );
        set.status = 400;
        return {
          success: false,
          error: `Metode pembayaran ${selectedRail.toUpperCase()} hanya tersedia untuk pembayaran minimal ${formatIdr(minForRail)}. Silakan gunakan QRIS atau metode lain.`,
          errorCode: "CHANNEL_NOT_ECONOMICAL",
        };
      }
    }

    const requestOrigin = resolveRequestOrigin(request);
    const finishPath = gatewayDescriptor(effectiveGatewayId)?.finishPath ?? "/checkout/success";
    const finishRedirectUrl = `${requestOrigin}${finishPath}?externalId=${existingTx.xenditExternalId}&ticket=${encodeURIComponent(body.ticket)}`;
    const hostedPayUrl = `${requestOrigin}/pay/${app.slug || app.id}?externalId=${existingTx.xenditExternalId}&ticket=${encodeURIComponent(body.ticket)}&email=${encodeURIComponent(existingTx.customerEmail)}&amount=${grossAmount}`;
    const grantDays = existingTx.grantDays ?? resolveAppGrantDays(app, 365);

    // Jika transaksi sebelumnya sudah punya order di Xendit, gunakan externalId unik per attempt agar tidak ditolak gateway
    const gatewayExternalId = existingTx.providerReferenceId
      ? `${existingTx.xenditExternalId}_m_${randomBytes(3).toString("hex")}`
      : existingTx.xenditExternalId;

    let orderResult: Awaited<ReturnType<typeof gatewayAdapter.createOrder>>;
    try {
      orderResult = await gatewayAdapter.createOrder({
        externalId: gatewayExternalId,
        appSlug: app.slug || app.id,
        amount: grossAmount,
        payerEmail: existingTx.customerEmail,
        customerName: body.customerName || existingTx.customerName || undefined,
        description: `Lisensi ${app.name} (${grantDays} hari)`,
        returnUrl: app.redirectUrl || undefined,
        finishRedirectUrl,
        scenario: "API",
        paymentRail: selectedRail,
        vaBank: resolvedBank,
        ewalletChannel: body.ewalletChannel,
        ewalletPhone: body.ewalletPhone,
        retailOutlet: body.retailOutlet,
      });
    } catch (err) {
      if (newlyRedeemedCouponId) {
        await CouponService.rollback(newlyRedeemedCouponId, app.id).catch(() => {});
      }
      throw err;
    }

    const gatewayDescriptorForTx = gatewayDescriptor(effectiveGatewayId);
    const savedChannel = resolveSavedChannelLabel({
      orderPaymentRail: orderResult.paymentRail,
      vaBank: orderResult.vaBank,
      selectedBank,
      retailOutlet: orderResult.retailOutlet || body.retailOutlet,
      ewalletChannel: body.ewalletChannel,
      qrChannelLabel: gatewayDescriptorForTx?.qrChannelLabel,
    });
    const estimatedGatewayFee =
      effectiveGatewayId === "sandbox"
        ? 0
        : estimateGatewayFee(grossAmount, savedChannel, morPolicy.processingFeeIdr);
    const netAmount =
      !isSandboxApp && effectiveGatewayId === "xendit" && morPolicy.passGatewayFeeToBuilder
        ? Math.max(0, grossAmount - platformFee - estimatedGatewayFee)
        : baseNetAmount;
    const invoiceUrl = orderResult.actionUrl || hostedPayUrl;
    const expiryDate = orderResult.expiryDate;

    const [updatedTx] = await db
      .update(transactions)
      .set({
        paymentProvider: effectiveGatewayId,
        providerReferenceId: orderResult.orderId,
        xenditInvoiceId: orderResult.orderId,
        xenditInvoiceUrl: invoiceUrl,
        paymentCode: orderResult.paymentCode || null,
        qrDataUrl: orderResult.qrDataUrl || null,
        paymentExpiresAt: expiryDate ? new Date(expiryDate) : null,
        paymentChannel: savedChannel,
        customerName: body.customerName || existingTx.customerName,
        grossAmount,
        platformFee,
        netAmount,
        estimatedGatewayFee,
        couponCode: appliedCouponCode || null,
        discountAmount,
        updatedAt: new Date(),
      })
      .where(and(eq(transactions.id, existingTx.id), eq(transactions.paymentStatus, "PENDING")))
      .returning();

    if (!updatedTx) {
      if (newlyRedeemedCouponId) {
        await CouponService.rollback(newlyRedeemedCouponId, app.id).catch(() => {});
      }
      set.status = 409;
      return { success: false, error: "Transaksi tidak lagi berstatus PENDING." };
    }

    if (previousCouponCode && (newlyRedeemedCouponId || isRemovingCoupon)) {
      await CouponService.rollback(previousCouponCode, app.id).catch(() => {});
    }

    const resolvedMode = isSandboxApp ? "sandbox" : "live";
    return {
      success: true,
      transactionId: updatedTx.id,
      ticket: body.ticket,
      mode: resolvedMode,
      checkoutFlow: "hosted",
      needsMethodSelection: false,
      checkoutUrl: invoiceUrl,
      actionUrl: orderResult.actionUrl,
      hostedPayUrl,
      scenario: orderResult.scenario ?? "API",
      paymentRail: orderResult.paymentRail,
      paymentCode: orderResult.paymentCode,
      qrDataUrl: orderResult.qrDataUrl,
      vaBank: orderResult.vaBank,
      retailOutlet: orderResult.retailOutlet,
      paymentGateway: effectiveGatewayId,
      amount: grossAmount,
      listPrice,
      discountAmount,
      discountPercent,
      grantDays,
      couponCode: appliedCouponCode || undefined,
      message: "Metode pembayaran berhasil disiapkan",
      platformFee,
      netDisbursementAmount: netAmount,
    };
  } catch (err: any) {
    logger.error("[handleSelectCheckoutMethod Error]", err);
    set.status = 400;
    return {
      success: false,
      error: formatCheckoutCatchError(err),
    };
  }
}
