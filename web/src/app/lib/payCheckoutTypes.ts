export interface ProductPriceItem {
  id: string;
  name: string;
  pricingModel: string;
  billingInterval?: string | null;
  amountIdr: number;
  amountUsdCents: number;
  minAmountIdr?: number | null;
  licenseType: string;
  maxSeats: number;
  maintenanceDays?: number | null;
  creditsGrant?: number | null;
}

export interface CheckoutProductMeta {
  appId: string;
  name: string;
  slug: string;
  productMode?: string;
  priceCents: number;
  currency: string;
  sandboxMode: boolean;
  effectiveTestMode?: boolean;
  canTestCheckout?: boolean;
  prices: ProductPriceItem[];
  vendorBranding?: {
    businessName?: string;
    supportEmail?: string;
    websiteUrl?: string;
    invoiceFooter?: string;
    logoUrl?: string;
    brandColor?: string;
    checkoutSuccessUrl?: string;
  } | null;
}

export function pickInitialPlan(prices: ProductPriceItem[], preferredPriceId = "") {
  if (!prices.length) return null;
  return (preferredPriceId ? prices.find((p) => p.id === preferredPriceId) : null) || prices[0];
}

export function resolvePlanDefaults(chosen: ProductPriceItem | null, fallbackCurrency: string) {
  if (chosen) {
    const isUsd = chosen.amountIdr <= 0 && chosen.amountUsdCents > 0;
    return {
      currency: (isUsd ? "USD" : "IDR") as "IDR" | "USD",
      method: (isUsd ? "card" : "qris") as "qris" | "card",
      customAmount:
        chosen.pricingModel === "pwyw" ? chosen.minAmountIdr || chosen.amountIdr || 50000 : null,
    };
  }
  const isUsd = fallbackCurrency === "USD";
  return {
    currency: (isUsd ? "USD" : "IDR") as "IDR" | "USD",
    method: (isUsd ? "card" : "qris") as "qris" | "card",
    customAmount: null,
  };
}

export interface LivePayState {
  transactionId: string;
  ticket: string;
  paymentMethod: "qris" | "va" | "card";
  amountCents: number;
  currency: "IDR" | "USD";
  qrDataUrl?: string;
  bankCode?: string;
  accountNumber?: string;
}

export function computeCheckoutUnitAmount(
  product: CheckoutProductMeta | null,
  plan: ProductPriceItem | null,
  currency: "IDR" | "USD",
  customAmount: number
): number {
  if (!product) return 0;
  if (!plan) return product.priceCents;
  if (plan.pricingModel === "pwyw") return Math.max(0, customAmount || 0);
  return currency === "USD" ? plan.amountUsdCents : plan.amountIdr;
}

export function parsePayQueryParams(search: string) {
  const params = new URLSearchParams(search);
  const qApp = (params.get("app") || params.get("appId") || "").trim();
  const qPrice = (params.get("price") || "").trim();
  const qTest = (params.get("test") || params.get("testMode") || params.get("mode") || "")
    .trim()
    .toLowerCase();
  return {
    appId: qApp,
    priceId: qPrice,
    isTestMode: qTest === "1" || qTest === "true" || qTest === "test",
  };
}

export function resolveCheckoutBranding(product: CheckoutProductMeta | null) {
  const b = product?.vendorBranding || null;
  const brandName = b?.businessName?.trim() || "";
  const brandLogo = b?.logoUrl?.trim() || "";
  const rawColor = b?.brandColor?.trim() || "";
  const brandColor = /^#[0-9a-fA-F]{6}$/.test(rawColor) ? rawColor : "";
  let primaryBtnStyle: Record<string, string> | undefined;
  if (brandColor) {
    const r = parseInt(brandColor.slice(1, 3), 16);
    const g = parseInt(brandColor.slice(3, 5), 16);
    const bl = parseInt(brandColor.slice(5, 7), 16);
    const yiq = (r * 299 + g * 587 + bl * 114) / 1000;
    primaryBtnStyle = { backgroundColor: brandColor, color: yiq >= 150 ? "#0f172a" : "#ffffff" };
  }
  return { branding: b, brandName, brandLogo, brandColor, primaryBtnStyle };
}

export function syncCheckoutDocumentMeta(
  product: CheckoutProductMeta | null,
  brandName: string,
  brandLogo: string
) {
  if (typeof document === "undefined" || !product) return;
  document.title = `Checkout — ${brandName || product.name}`;
  if (brandLogo) {
    const link = document.getElementById("checkout-favicon") as HTMLLinkElement | null;
    if (link) link.href = brandLogo;
  }
}
