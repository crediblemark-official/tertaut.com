export interface PlanCheckoutModalState {
  open: boolean;
  planTier: string;
  label: string;
  amountIdr: number;
  method: "qris" | "va" | "ewallet" | "otc" | "card" | "paylater";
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
