import type { GatewayId } from "./registry";

/**
 * Unified Payment Gateway Interface
 * Mendefinisikan kontrak seragam untuk gateway Xendit dan simulator sandbox
 * agar kode checkout, status polling, dan disbursement terisolasi 100% tanpa bentrok.
 */

export interface CreateGatewayOrderParams {
  externalId: string;
  appSlug?: string;
  amount: number;
  payerEmail: string;
  customerName?: string;
  description: string;
  returnUrl?: string;
  finishRedirectUrl?: string;
  paymentRail?: "qris" | "va" | "ewallet" | "card" | "retail" | string;
  vaBank?: string;
  ewalletChannel?: string;
  ewalletPhone?: string;
  retailOutlet?: "ALFAMART" | "INDOMARET" | string;
  scenario?: "API" | "REDIRECT";
  paymentMethods?: string[];
  demoMode?: boolean;
}

export interface GatewayOrderResponse {
  orderId: string;
  checkoutUrl: string;
  expiryDate?: string;
  scenario?: "API" | "REDIRECT";
  paymentRail?: string;
  paymentCode?: string;
  qrDataUrl?: string;
  actionUrl?: string;
  vaBank?: string;
  retailOutlet?: string;
}

export interface GatewayStatusResponse {
  isPaid: boolean;
  isExpired: boolean;
  isFailed: boolean;
  paidAmount?: number;
  paymentCode?: string;
  paymentChannel?: string;
  raw?: any;
}

export interface GatewayDisbursementParams {
  externalId: string;
  amount: number;
  bankCode: string;
  accountHolderName: string;
  accountNumber: string;
  description: string;
}

export interface GatewayDisbursementResponse {
  id: string;
  externalId: string;
  amount: number;
  bankCode: string;
  accountHolderName: string;
  status: string;
}

export interface MorBreakdown {
  grossAmount: number;
  platformFee: number;
  netAmount: number;
}

export interface PaymentGatewayAdapter {
  /** Id gateway — diturunkan dari registry (`./registry`), bukan union literal. */
  readonly id: GatewayId;
  readonly displayName: string;

  /**
   * Hitung pemotongan Merchant of Record (default 5% platform, 95% net builder)
   */
  calculateMor(amount: number, feeRatePercent?: number): MorBreakdown;

  /**
   * Buat sesi order pembayaran
   */
  createOrder(params: CreateGatewayOrderParams): Promise<GatewayOrderResponse>;

  /**
   * Cek / query status transaksi langsung ke server gateway (sinkronisasi polling)
   */
  queryOrderStatus(params: {
    externalId: string;
    referenceNo?: string;
  }): Promise<GatewayStatusResponse>;

  /**
   * Verifikasi keamanan webhook callback
   */
  verifyWebhook(
    headers: Record<string, string | undefined>,
    body?: any,
    requestPath?: string
  ): Promise<boolean>;

  /**
   * Eksekusi pencairan dana ke rekening bank builder
   */
  createDisbursement(params: GatewayDisbursementParams): Promise<GatewayDisbursementResponse>;

  /** Opsional: verifikasi kesesuaian nomor rekening dan nama pemilik via gateway (Name Validator). */
  verifyPayoutRecipient?(params: {
    bankCode: string;
    accountNumber: string;
    accountHolderName: string;
  }): Promise<{ verified: boolean; registeredName?: string; reason?: string }>;

  createRefund?(params: GatewayRefundParams): Promise<GatewayMoneyStatus>;
  queryRefund?(params: GatewayRefundParams & { id?: string }): Promise<GatewayMoneyStatus>;
  queryDisbursement?(params: { id?: string; externalId: string }): Promise<GatewayMoneyStatus>;

  /**
   * Mengambil daftar channel pembayaran yang aktif secara dinamis dari gateway
   */
  getPaymentChannels?(): Promise<GatewayChannelsResponse>;
}

export interface GatewayChannelsResponse {
  channels?: Array<{
    channelCode: string;
    channelCategory: string;
    isEnabled: boolean;
    name: string;
  }>;
  activeRails: Array<"qris" | "va" | "ewallet" | "card" | "retail">;
  activeBanks: string[];
  activeEwallets: string[];
  activeRetails: string[];
  qrisEnabled: boolean;
  cardEnabled?: boolean;
}

export interface GatewayMoneyStatus {
  id?: string;
  status: "PROCESSING" | "COMPLETED" | "FAILED" | "UNKNOWN";
  amount?: number;
}
export interface GatewayRefundParams {
  externalId: string;
  referenceNo: string;
  originalExternalId: string;
  amount: number;
  reason: string;
}
