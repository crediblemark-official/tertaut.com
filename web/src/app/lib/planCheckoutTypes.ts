export interface PlanCheckoutModalState {
  open: boolean;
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
