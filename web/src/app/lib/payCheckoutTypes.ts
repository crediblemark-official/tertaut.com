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
