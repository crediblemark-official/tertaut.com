export type PlanCheckoutStep = "region" | "local" | "global";

export interface PlanCheckoutModalState {
  open: boolean;
  step: PlanCheckoutStep;
  planTier: string;
  label: string;
  amountIdr: number;
  amountUsdCents?: number;
  method: "qris" | "va" | "ewallet" | "otc" | "card" | "paylater" | "polar";
  bankCode: string;
  channelCode: string;
  qrId?: string;
  qrString?: string;
  qrDataUrl?: string;
  vaId?: string;
  accountNumber?: string;
  actionUrl?: string;
  paymentCode?: string;
  retailOutlet?: string;
  checkoutUrl?: string;
  referenceId?: string;
  sandboxMode?: boolean;
  paid?: boolean;
  errorMsg?: string;
}

export const PLAN_CHECKOUT_META: Record<
  string,
  { label: string; amountIdr: number; amountUsdCents: number }
> = {
  starter: { label: "Tertaut Starter ($9/bln)", amountIdr: 149_000, amountUsdCents: 900 },
  indie_pro: { label: "Tertaut Indie / Pro ($29/bln)", amountIdr: 479_000, amountUsdCents: 2900 },
  scale: { label: "Tertaut Scale ($99/bln)", amountIdr: 1_599_000, amountUsdCents: 9900 },
  enterprise: {
    label: "Tertaut Enterprise ($399/bln)",
    amountIdr: 6_399_000,
    amountUsdCents: 39900,
  },
};

export const VA_BANKS = [
  { code: "BNI", name: "Bank Negara Indonesia" },
  { code: "BRI", name: "Bank Rakyat Indonesia" },
  { code: "MANDIRI", name: "Bank Mandiri" },
  { code: "PERMATA", name: "Bank Permata" },
  { code: "BSI", name: "Bank Syariah Indonesia" },
  { code: "CIMB", name: "CIMB Niaga" },
  { code: "BSS", name: "Bank Sahabat Sampoerna" },
];

export const EWALLETS = [
  { code: "OVO", name: "Push notifikasi ke HP OVO" },
  { code: "SHOPEEPAY", name: "Bayar lewat Shopee" },
  { code: "ASTRAPAY", name: "Bayar lewat AstraPay" },
];

export const OTCS = [
  { code: "ALFAMART", name: "Kasir Alfamart / Alfamidi" },
  { code: "INDOMARET", name: "Kasir Indomaret" },
];
