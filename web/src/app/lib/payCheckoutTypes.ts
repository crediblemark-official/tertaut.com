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
  priceCents: number;
  currency: string;
  sandboxMode: boolean;
  enabledProviders: string[];
  prices: ProductPriceItem[];
  vendorBranding?: {
    businessName?: string;
    supportEmail?: string;
    websiteUrl?: string;
    invoiceFooter?: string;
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
