/**
 * @tertaut/sdk Types & Interfaces
 */

/** Diturunkan dari prefiks `apiKey`: `tt_live_` → production, `tt_test_` → sandbox. */
export type TertautEnvironment = "production" | "sandbox" | "server";

export interface TertautConfig {
  /** Project API key (`tt_live_...` / `tt_test_...`). */
  apiKey: string;
  /** Base URL server tertaut, mis. `https://tertaut.com` atau `http://localhost:8081`. Wajib diisi. */
  baseUrl: string;
  /** ID aplikasi tertaut. Wajib diisi untuk operasi client/licensing; opsional untuk S2S. */
  appId?: string;
  /** Timeout request HTTP dalam milidetik (default: 15_000ms). */
  timeoutMs?: number;
}

/**
 * Kontrak internal yang dipakai seluruh modul SDK.
 * - `request` mengembalikan `Response` mentah (dipakai SSE streaming).
 * - `requestJson` mem-parse body dan melempar `TertautError` bertipe saat HTTP error.
 */
export interface TertautExecutor {
  request: (path: string, init?: RequestInit) => Promise<Response>;
  requestJson: <T = any>(path: string, init?: RequestInit) => Promise<T>;
  appId: string;
  baseUrl: string;
  apiKey: string;
}

export interface CheckoutOptions {
  /** Nominal dalam rupiah. Opsional — server memakai harga produk sebagai nilai otoritatif. */
  amount?: number;
  customerEmail: string;
  redirectUrl?: string;
  couponCode?: string;
  /** Alias dari `customerEmail`; dipakai bila `customerEmail` tidak diisi. */
  buyerEmail?: string;
  grantDays?: number;
  /** Referensi produk via slug, sebagai alternatif dari `appId` yang diambil dari konstruktor. */
  appSlug?: string;
  slug?: string;
  /** Paksa payment rail tertentu, mis. meniru perilaku tombol pembayaran di dashboard. */
  paymentGateway?: string;
  /**
   * Rail pembayaran. Ketersediaan bergantung gateway aktif:
   * - `qris` | `va` | `ewallet` → semua gateway
   * - `card` | `retail`           → Xendit
   *
   * Mengirim rail yang tidak didukung gateway aktif akan ditolak gateway itu.
   * Bila dikosongkan, server memakai rail default dari produk.
   */
  paymentRail?: "qris" | "va" | "ewallet" | "card" | "retail";
  /** Alias dari `paymentRail`; dipakai bila `paymentRail` tidak diisi. */
  preferredPaymentChannel?: string;
  vaBank?: string;
  bank?: string;
  ewalletChannel?: string;
  retailOutlet?: string;
  /** Nomor telepon / ponsel pembeli (wajib diisi bila memilih rail ewallet OVO, mis. 08123456789). */
  ewalletPhone?: string;
  phone?: string;
  /** Nominal kustom (hanya untuk produk yang mengizinkan harga bebas). */
  customAmount?: number;
  /** Aktifkan free trial bila produk punya `trialPeriodDays > 0`. */
  startTrial?: boolean;
  isTrial?: boolean;
  /** Nama pembeli / pelanggan untuk faktur dan receipt email. */
  customerName?: string;
  /** Metadata bebas (misal userId, tier, seats) yang dikembalikan di webhook payment.success. */
  metadata?: Record<string, any>;
  /**
   * Jika di-set `false`, SDK tidak akan otomatis mengalihkan browser via `window.location.href`.
   * Berguna untuk integrasi in-app headless, modal, extension, atau SPA. (Default: true).
   */
  /** Paksa mode sandbox/test pada live checkout jika memakai `test_api_key`. */
  testMode?: boolean;
  autoRedirect?: boolean;
}

/** Struktur pengiriman akses digital non-lisensi (API key, file unduhan, atau private note). */
export interface CheckoutDeliveryPayload {
  fileDownload?: {
    enabled: boolean;
    downloadUrl?: string;
    fileName?: string;
    fileSize?: string;
    hashSha256?: string;
  };
  privateNote?: {
    enabled: boolean;
    note?: string;
  };
  apiAccess?: {
    enabled: boolean;
    endpointUrl?: string;
    instruction?: string;
    apiKey?: string;
  };
}

export interface CheckoutStatusResult {
  success: boolean;
  transactionId: string;
  paymentStatus: "PENDING" | "PAID" | "EXPIRED" | "FAILED" | string;
  licenseKey?: string | null;
  appId?: string;
  externalId?: string;
  amount?: number;
  listPrice?: number;
  discountAmount?: number;
  discountPercent?: number;
  couponCode?: string;
  qrDataUrl?: string;
  paymentCode?: string;
  channel?: string;
  paymentRail?: string;
  vaBank?: string;
  retailOutlet?: string;
  ewalletChannel?: string;
  /** URL redirect / deeplink untuk penyelesaian pembayaran e-wallet. */
  actionUrl?: string;
  /** Data pengiriman digital (file download, private note, apiAccess) saat status PAID. */
  delivery?: CheckoutDeliveryPayload;
  checkoutUrl?: string;
  mode?: "sandbox" | "live";
  needsMethodSelection?: boolean;
  paidAt?: string | null;
  message?: string;
}

/** Hasil `POST /api/v1/checkout/session`. Pada cabang free trial, lisensi terbit langsung. */
export interface CheckoutResult {
  checkoutUrl: string;
  transactionId: string;
  success?: boolean;
  message?: string;
  mode?: "sandbox" | "live";
  checkoutFlow?: "hosted" | "custom";
  needsMethodSelection?: boolean;
  /** Ticket HMAC berumur 45 menit — wajib disimpan untuk polling status & invoice. */
  ticket?: string;
  hostedPayUrl?: string;
  actionUrl?: string;
  paymentGateway?: string;
  paymentRail?: string;
  paymentCode?: string;
  qrDataUrl?: string;
  vaBank?: string;
  retailOutlet?: string;
  ewalletChannel?: string;
  scenario?: string;
  amount?: number;
  listPrice?: number;
  discountAmount?: number;
  discountPercent?: number;
  grantDays?: number;
  couponCode?: string;
  platformFee?: number;
  netDisbursementAmount?: number;
  expiresAt?: string;
  // Cabang free trial
  isTrial?: boolean;
  trialPeriodDays?: number;
  licenseKey?: string;
  redirectUrl?: string;
}

export interface LicenseValidateOptions {
  licenseKey: string;
  hardwareId?: string;
  appVersion?: string;
  platform?: "web" | "desktop" | "chrome_extension" | "android" | "general";
}

export interface LicenseVerifyOptions {
  licenseKey: string;
  hwid?: string;
  appVersion?: string;
}

export interface LicenseActivateOptions {
  licenseKey: string;
  hwid: string;
  deviceName?: string;
}

export interface LicenseDeactivateOptions {
  licenseKey: string;
  hwid: string;
}

export interface LicenseHeartbeatOptions {
  licenseKey: string;
  hwid: string;
  leaseKey: string;
  deviceName?: string;
}

export interface HeartbeatSessionOptions {
  licenseKey: string;
  hwid: string;
  leaseKey: string;
  deviceName?: string;
  /** Interval pengiriman heartbeat dalam detik (default: 60 detik). */
  intervalSeconds?: number;
  /** Otomatis coba aktivasi ulang (reacquire) saat lease terlepas bila kursi floating kembali tersedia. */
  autoReacquire?: boolean;
  /** Callback saat heartbeat berhasil diperpanjang. */
  onSuccess?: (res: LicenseHeartbeatResult) => void;
  /** Callback saat lease telah hangus atau kedaluwarsa (dilempar sebagai `HeartbeatLeaseError`). */
  onLeaseExpired?: (err: Error) => void;
  /** Callback saat lease berhasil diperoleh kembali melalui auto-reacquire. */
  onReacquired?: (newLeaseKey: string) => void;
  /** Callback saat terjadi error jaringan atau HTTP error lainnya. */
  onError?: (err: Error) => void;
}

export interface HeartbeatSession {
  stop: () => void;
  getLeaseKey: () => string;
  isActive: () => boolean;
  beatNow: () => Promise<LicenseHeartbeatResult>;
}

export interface LicenseCheckOptions {
  licenseKey: string;
  hwid?: string;
  appVersion?: string;
  platform?: "web" | "desktop" | "chrome_extension" | "android" | "general";
  /** Token offline Ed25519 untuk verifikasi lokal jika server tidak dapat dihubungi. */
  offlineToken?: string;
  /** Izinkan verifikasi lokal offline jika panggilan online mengalami kegagalan jaringan (default: true). */
  allowOfflineFallback?: boolean;
  /** Public key Ed25519 kustom (opsional). */
  publicKeyJwk?: JsonWebKey;
}

export interface LicenseCheckResult {
  valid: boolean;
  source: "online" | "offline";
  status: string;
  expiresAt: string | null;
  entitlements: Record<string, any>;
  licenseVersion: number;
  reason?: string;
  message?: string;
  /** Helper untuk mengecek apakah suatu feature flag aktif. */
  hasFeature: (featureName: string) => boolean;
  /** Helper untuk mengambil nilai konfigurasi feature flag dengan fallback default. */
  getFeature: <T = any>(featureName: string, defaultValue?: T) => T;
}

/**
 * Respons `POST /api/v1/licensing/validate`.
 * Catatan: endpoint ini tidak mengembalikan `seatsUsed`/`maxSeats`;
 * token offline untuk verifikasi lokal ada di `offlineGraceToken`.
 */
export interface LicenseValidateResult {
  valid: boolean;
  licenseKey?: string;
  status: string;
  expiresAt: string | null;
  /** Token offline Ed25519 hasil rotasi. Simpan token ini; token sebelumnya masuk JTI denylist. */
  offlineGraceToken?: string;
  entitlements?: Record<string, any>;
  licenseVersion?: number;
  reason?: string;
  message?: string;
  error?: string;
  minVersion?: string;
  currentVersion?: string;
}

/**
 * Respons `POST /api/v1/licensing/verify`.
 * Endpoint ini tidak mengembalikan seatsUsed/maxSeats.
 */
export interface LicenseVerifyResult {
  valid: boolean;
  status: string;
  gracePeriodRemainingDays: number | null;
  entitlements?: Record<string, any>;
  licenseVersion?: number;
  message?: string;
}

export interface LicenseActivateResult {
  success: boolean;
  message: string;
  data?: {
    licenseToken: string;
    status: string;
    expiresAt: string | null;
    seatsUsed: number;
    maxSeats: number;
    floating?: boolean;
    entitlements: Record<string, any>;
    licenseVersion: number;
    /** Hanya ada untuk lisensi floating. */
    leaseKey?: string;
    /** Hanya ada untuk lisensi floating: masa berlaku lease dalam detik. */
    leaseTtlSeconds?: number;
    /** Hanya ada untuk lisensi floating: interval heartbeat yang direkomendasikan. */
    heartbeatIntervalSeconds?: number;
  };
  activated?: boolean;
  error?: string;
  errorCode?: string;
}

export interface LicenseDeactivateResult {
  success: boolean;
  message?: string;
  error?: string;
}

/**
 * Respons `POST /api/v1/licensing/heartbeat`.
 * Server mengirim `leaseExpiresAt`; SDK menormalisasi ulang ke `expiresAt`
 * demi kompatibilitas konsumen lama.
 */
export interface LicenseHeartbeatResult {
  success: boolean;
  status?: string;
  expiresAt?: string;
  leaseExpiresAt?: string;
  leaseKey?: string;
  lastHeartbeatAt?: string;
  seatsUsed?: number;
  floating?: boolean;
  message?: string;
  reason?: string;
  error?: string;
  errorCode?: string;
}

export interface LicenseEntitlementsResult {
  valid: boolean;
  entitlements: Record<string, any>;
  licenseVersion: number;
  status?: string;
  reason?: string;
  message?: string;
  hasFeature: (featureName: string) => boolean;
  getFeature: <T = any>(featureName: string, defaultValue?: T) => T;
}

/** Hasil verifikasi offline token secara lokal (tanpa request ke server). */
export interface OfflineTokenVerifyResult {
  valid: boolean;
  reason?: string;
  claims?: {
    typ?: string;
    lic?: string;
    app?: string;
    mode?: "sandbox" | "live";
    hw?: string | null;
    eml?: string | null;
    seats?: number;
    feat?: Record<string, any> | null;
    vfl?: string | null;
    jti?: string;
    iat?: number;
    exp?: number;
  };
}

/**
 * Hasil verifikasi offline token secara online. Berbeda dari verifikasi lokal:
 * endpoint ini mengecek JTI denylist dan status lisensi terkini di server.
 */
export interface OnlineOfflineTokenVerifyResult {
  valid: boolean;
  licenseKey?: string;
  appId?: string;
  hardwareHash?: string;
  seats?: number;
  expiresAt?: string | null;
  mode?: string;
  reason?: string;
}

// S2S Types
export interface S2SIssueOptions {
  appId?: string;
  customerEmail: string;
  grantDays?: number;
  maxSeats?: number;
  platform?: "web" | "desktop" | "chrome_extension" | "android" | "general";
  features?: Record<string, any>;
  licenseVersion?: number;
}

export interface S2SIssueBatchOptions {
  appId?: string;
  items: Array<{
    customerEmail: string;
    grantDays?: number;
    maxSeats?: number;
    platform?: "web" | "desktop" | "chrome_extension" | "android" | "general";
    features?: Record<string, any>;
  }>;
}

export interface S2SRevokeOptions {
  licenseKey: string;
  /** Alasan pencabutan lisensi untuk audit trail dan denylist (opsional). */
  reason?: string;
}

export interface S2SRevokeBatchOptions {
  licenseKeys: string[];
}

export interface S2STransferOptions {
  licenseKey: string;
  newCustomerEmail: string;
}

export interface S2SWebhookCreateOptions {
  url: string;
  events?: string[];
  secret?: string;
  isActive?: boolean;
}

export interface S2SEventsFilter {
  licenseKey?: string;
  appId?: string;
  event?: string;
  actorType?: string;
  limit?: number;
}

export interface ValidateCouponOptions {
  couponCode: string;
  amount?: number;
  appId?: string;
  slug?: string;
}

export interface ValidateCouponResult {
  valid: boolean;
  message?: string;
  errorCode?: string;
  coupon?: {
    code: string;
    discountPercent: number;
  };
  discountPercent?: number;
  discountAmount?: number;
  payableAmount?: number;
  finalAmount?: number;
}

export interface PaymentChannelsResult {
  success: boolean;
  channels: Array<{
    id: string;
    name: string;
    rail: string;
    category?: string;
    fee?: { type: "flat" | "percent"; value: number };
    banks?: string[];
    outlets?: string[];
    ewallets?: string[];
  }>;
  activeGateway?: string;
}
