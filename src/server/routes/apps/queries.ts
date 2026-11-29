import { db } from "../../db";
import { apps, builders, transactions, licenses, platformSettings } from "../../db/schema";
import { eq, desc, count, sql, and, inArray, or } from "drizzle-orm";
import { config as appConfig } from "../../config";
import { resolveCurrentBuilder, seedSandboxBuilderIfNeeded } from "./builder";
import { getActivePaymentGateway } from "../../services/payments/paymentGateway";

interface RequestHeadersContext {
  request: { headers: Headers };
  set: { status?: number | string };
}

interface ModeQueryContext {
  query: { mode?: string };
  request: { headers: Headers };
}

interface SlugParamContext {
  params: { slug: string };
  set: { status?: number | string };
}

/**
 * Profil builder saat ini (sinyal dashboard) — termasuk secret API key untuk S2S
 */
export async function handleGetBuilderMyself({ request: { headers }, set }: RequestHeadersContext) {
  const { builder, isAdmin } = await resolveCurrentBuilder(headers);
  if (!builder && !isAdmin) {
    set.status = 401;
    return { error: "Sesi tidak ditemukan." };
  }
  if (!builder) {
    set.status = 404;
    return { error: "Profil builder tidak ditemukan." };
  }
  return {
    success: true,
    builder: {
      id: builder.id,
      email: builder.email,
      name: builder.name,
      apiKey: builder.apiKey,
      secretApiKey: builder.secretApiKey || "",
    },
  };
}

/**
 * Perbarui nama tampilan profil builder saat ini
 */
export async function handleUpdateBuilderMyself({
  body,
  request: { headers },
  set,
}: {
  body: { name: string };
  request: { headers: Headers };
  set: { status?: number | string };
}) {
  const { builder, isAdmin } = await resolveCurrentBuilder(headers);
  if (!builder && !isAdmin) {
    set.status = 401;
    return { error: "Sesi tidak ditemukan." };
  }
  if (!builder) {
    set.status = 404;
    return { error: "Profil builder tidak ditemukan." };
  }

  const cleanName = (body?.name || "").trim();
  if (!cleanName || cleanName.length > 100) {
    set.status = 400;
    return { error: "Nama builder wajib diisi (maksimal 100 karakter)." };
  }

  const [updated] = await db
    .update(builders)
    .set({ name: cleanName, updatedAt: new Date() })
    .where(eq(builders.id, builder.id))
    .returning();

  return {
    success: true,
    builder: {
      id: updated.id,
      email: updated.email,
      name: updated.name,
    },
  };
}

/**
 * Ambil daftar aplikasi (scoped ke builder pemilik kecuali admin)
 */
export async function handleListApps({ query, request: { headers } }: ModeQueryContext) {
  const { builder, isAdmin } = await resolveCurrentBuilder(headers);

  // Auto-seed builder & sample app HANYA di mode sandbox (development)
  if (appConfig.isSandbox && !builder) {
    await seedSandboxBuilderIfNeeded();
  }

  if (!isAdmin && !builder) {
    return { success: true, apps: [] };
  }

  const conditions: any[] = [];
  if (query?.mode === "sandbox" || query?.mode === "live") {
    conditions.push(eq(apps.mode, query.mode));
  }
  if (!isAdmin && builder) {
    conditions.push(eq(apps.builderId, builder.id));
  }

  const allApps = await db.query.apps.findMany({
    where: conditions.length > 0 ? and(...conditions) : undefined,
    orderBy: [desc(apps.createdAt)],
  });

  return { success: true, apps: allApps };
}

/**
 * Ambil ringkasan KPI Dashboard (GMV, Lisensi Aktif, Validasi Konversi)
 */
export async function handleStatsOverview({ query, request: { headers } }: ModeQueryContext) {
  const emptyStats = {
    totalGMV: 0,
    netEarnings: 0,
    platformFeeCollected: 0,
    activeLicenses: 0,
    totalTransactions: 0,
  };

  const { builder, isAdmin } = await resolveCurrentBuilder(headers);
  if (!isAdmin && !builder) {
    return emptyStats;
  }

  const appConditions: any[] = [];
  if (query?.mode === "sandbox" || query?.mode === "live") {
    appConditions.push(eq(apps.mode, query.mode));
  }
  if (!isAdmin && builder) {
    appConditions.push(eq(apps.builderId, builder.id));
  }

  let appIds: string[] | null = null;
  if (appConditions.length > 0) {
    const rows = await db
      .select({ id: apps.id })
      .from(apps)
      .where(and(...appConditions));
    appIds = rows.map((r) => r.id);
    if (appIds.length === 0) return emptyStats;
  }

  const txScope = appIds ? inArray(transactions.appId, appIds) : undefined;
  const licenseScope = appIds ? inArray(licenses.appId, appIds) : undefined;

  const [allTxCount] = await db
    .select({ count: sql<number>`count(*)::int` })
    .from(transactions)
    .where(txScope);

  const [paidTxAgg] = await db
    .select({
      totalGMV: sql<number>`COALESCE(SUM(${transactions.grossAmount}), 0)::int`,
      netEarnings: sql<number>`COALESCE(SUM(${transactions.netAmount}), 0)::int`,
    })
    .from(transactions)
    .where(
      txScope
        ? and(eq(transactions.paymentStatus, "PAID"), txScope)
        : eq(transactions.paymentStatus, "PAID")
    );

  const [activeLicensesCount] = await db
    .select({ count: sql<number>`count(*)::int` })
    .from(licenses)
    .where(
      licenseScope
        ? and(eq(licenses.status, "ACTIVE"), licenseScope)
        : eq(licenses.status, "ACTIVE")
    );

  const totalGMV = paidTxAgg?.totalGMV || 0;
  const netEarnings = paidTxAgg?.netEarnings || 0;
  const activeLicenses = activeLicensesCount?.count || 0;

  return {
    totalGMV,
    netEarnings,
    platformFeeCollected: totalGMV - netEarnings,
    activeLicenses,
    totalTransactions: allTxCount?.count || 0,
  };
}

/**
 * Ambil KPI ringkasan Katalog Produk riil dari DB (Active Products, Sales 30d, Subscriptions, Customers 30d)
 */
export async function handleStatsCatalog({ query, request: { headers } }: ModeQueryContext) {
  const emptyStats = {
    activeProducts: 0,
    archivedProducts: 0,
    sales30d: 0,
    activeSubscriptions: 0,
    acrossProducts: 0,
    customers30d: 0,
  };

  const { builder, isAdmin } = await resolveCurrentBuilder(headers);
  if (!isAdmin && !builder) {
    return emptyStats;
  }

  const appConditions: any[] = [];
  if (query?.mode === "sandbox" || query?.mode === "live") {
    appConditions.push(eq(apps.mode, query.mode));
  }
  if (!isAdmin && builder) {
    appConditions.push(eq(apps.builderId, builder.id));
  }

  const appRows = await db
    .select({ id: apps.id, pricingType: apps.pricingType })
    .from(apps)
    .where(appConditions.length > 0 ? and(...appConditions) : undefined);

  const appIds = appRows.map((r) => r.id);
  if (appIds.length === 0) return emptyStats;

  const txScope = inArray(transactions.appId, appIds);
  const licenseScope = inArray(licenses.appId, appIds);

  const [txAgg] = await db
    .select({
      sales30d: sql<number>`count(*)::int`,
      customers30d: sql<number>`count(distinct ${transactions.customerEmail})::int`,
    })
    .from(transactions)
    .where(
      and(
        eq(transactions.paymentStatus, "PAID"),
        sql`${transactions.createdAt} >= NOW() - INTERVAL '30 days'`,
        txScope
      )
    );

  // R2: Filter active subscriptions hanya dari produk yang bertipe subscription
  const subAppIds = appRows.filter((a) => a.pricingType === "subscription").map((a) => a.id);
  const subLicenseScope = subAppIds.length > 0 ? inArray(licenses.appId, subAppIds) : sql`1 = 0`;

  const [licAgg] = await db
    .select({
      activeSubs: sql<number>`count(*)::int`,
      acrossProducts: sql<number>`count(distinct ${licenses.appId})::int`,
    })
    .from(licenses)
    .where(and(eq(licenses.status, "ACTIVE"), subLicenseScope));

  return {
    activeProducts: appIds.length,
    archivedProducts: 0,
    sales30d: txAgg?.sales30d || 0,
    activeSubscriptions: licAgg?.activeSubs || 0,
    acrossProducts: licAgg?.acrossProducts || 0,
    customers30d: txAgg?.customers30d || 0,
  };
}

/**
 * Cek ketersediaan slug unik secara real-time (FR-1.2)
 */
export async function handleCheckSlug({ params: { slug } }: { params: { slug: string } }) {
  const existing = await db.query.apps.findFirst({
    where: eq(apps.slug, slug),
  });
  return { slug, available: !existing };
}

/**
 * Ambil detail publik aplikasi berdasarkan slug (URL /pay/:slug)
 */
export async function handleGetBySlug({ params: { slug }, set }: SlugParamContext) {
  let app = await db.query.apps.findFirst({
    where: or(eq(apps.slug, slug), eq(apps.id, slug)),
  });

  const DEMO_SLUGS = [
    "fastmail-ai",
    "saas-starter-kit",
    "indoocr-api",
    "vibecoder-vip",
    "smartai-proxy",
  ];
  if (!app && DEMO_SLUGS.includes(slug)) {
    try {
      const { ensureDemoData } = await import("../../db/ensureDemo");
      await ensureDemoData();
      app = await db.query.apps.findFirst({
        where: eq(apps.slug, slug),
      });
    } catch {}
  }

  if (!app) {
    set.status = 404;
    return { error: "Product not found" };
  }

  const isDemoFastMail = app.slug === "fastmail-ai";
  const isSandbox = isDemoFastMail || app.mode === "sandbox";

  const checkoutModeRow = await db.query.platformSettings.findFirst({
    where: eq(platformSettings.key, "checkout_mode"),
  });
  const checkoutMode = checkoutModeRow?.value === "hosted" ? "hosted" : "custom";

  // Untuk aplikasi sandbox, gunakan gateway adapter sandbox sehingga seluruh
  // opsi simulator (QRIS, VA, E-Wallet, Retail) aktif dan dapat diuji.
  // Untuk mode live, gunakan gateway pembayaran platform riil (Xendit).
  const platformGateway = await getActivePaymentGateway();
  const effectiveGateway = isSandbox ? "sandbox" : platformGateway;

  let availableChannels = undefined;
  try {
    const { getPaymentGateway } = await import("../../services/payments/gateways");
    const gateway = getPaymentGateway(effectiveGateway);
    if (gateway.getPaymentChannels) {
      availableChannels = await gateway.getPaymentChannels();
    }
  } catch {}

  let channelMinAmounts: Record<string, number> | undefined;
  if (!isSandbox) {
    try {
      const { resolveMorPricingPolicy } = await import("../../services/payments/mor");
      const { resolveMinPayableForRail } = await import("../../utils/payment");
      const policy = await resolveMorPricingPolicy();
      channelMinAmounts = {
        qris: resolveMinPayableForRail(
          "qris",
          policy.feePercent,
          policy.fixedFeeIdr,
          policy.processingFeeIdr,
          policy.minPaidCheckoutAmount,
          policy.passGatewayFeeToBuilder
        ),
        va: resolveMinPayableForRail(
          "va",
          policy.feePercent,
          policy.fixedFeeIdr,
          policy.processingFeeIdr,
          policy.minPaidCheckoutAmount,
          policy.passGatewayFeeToBuilder
        ),
        ewallet: resolveMinPayableForRail(
          "ewallet",
          policy.feePercent,
          policy.fixedFeeIdr,
          policy.processingFeeIdr,
          policy.minPaidCheckoutAmount,
          policy.passGatewayFeeToBuilder
        ),
        retail: resolveMinPayableForRail(
          "retail",
          policy.feePercent,
          policy.fixedFeeIdr,
          policy.processingFeeIdr,
          policy.minPaidCheckoutAmount,
          policy.passGatewayFeeToBuilder
        ),
      };
    } catch {}
  }

  return {
    id: app.id,
    name: app.name,
    slug: app.slug,
    mode: isDemoFastMail ? "sandbox" : app.mode,
    checkoutMode: checkoutMode,
    activePaymentGateway: effectiveGateway,
    availableChannels,
    channelMinAmounts,
    targetPrice: app.targetPrice,
    pricingType: app.pricingType,
    billingPeriod: app.billingPeriod,
    trialPeriodDays: app.trialPeriodDays ?? 0,
    licenseKeyEnabled: app.deliveryConfig?.licenseKey?.enabled !== false,
    description: app.description,
    headline: app.headline || app.name,
    subheadline: app.subheadline || app.description,
    mediaUrl: app.mediaUrl,
    logoUrl: app.logoUrl || null,
    brandColor: app.brandColor || "#0D9488",
    valueProps: app.valueProps || [],
    ctaText: app.ctaText || "Beli Sekarang",
    redirectUrl: app.redirectUrl,
  };
}
