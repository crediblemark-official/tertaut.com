/**
 * @tertaut/sdk
 * Comprehensive Multi-Platform Developer SDK (~16 KB minified, ~5 KB gzipped, zero dependency)
 * Multi-Platform: Browser, Chrome Extension, Desktop (Tauri/Electron), Node.js, Bun, React Native
 */

import {
  executeCheckout,
  getPaymentStatus,
  validateCoupon,
  getPaymentChannels,
  simulateSandboxPayment,
} from "./modules/checkout";
import { LicensingModule } from "./modules/licensing";
import { PaymentsModule } from "./modules/payments";
import { S2SModule } from "./modules/s2s";
import { verifyWebhookSignature } from "./utils/crypto";
import { createTertautError } from "./errors";

import type {
  TertautConfig,
  TertautEnvironment,
  TertautExecutor,
  CheckoutOptions,
  CheckoutResult,
  CheckoutStatusResult,
  ValidateCouponOptions,
  ValidateCouponResult,
  PaymentChannelsResult,
} from "./types";

export * from "./types";
export * from "./errors";
export type {
  CreateManagedPaymentOptions,
  ManagedPaymentCreateResult,
  ManagedPaymentRecord,
} from "./modules/payments";
export { verifyEd25519LeaseOffline } from "./modules/offlineEd25519";
export type {
  SignedLicenseLease,
  LicenseLeasePayload,
  OfflineVerifyOptions,
  OfflineVerifyResult,
} from "./modules/offlineEd25519";

export class Tertaut {
  public apiKey: string;
  public appId: string;
  public baseUrl: string;
  public environment: TertautEnvironment;
  public timeoutMs: number;

  public licensing: LicensingModule;
  public payments: PaymentsModule;
  public s2s: S2SModule;

  constructor(config: TertautConfig) {
    if (!config || typeof config !== "object") {
      throw new Error("[Tertaut SDK] config is required.");
    }
    if (!config.apiKey || !/^(tt_(live|test|secret)|mp_(live|test))_/.test(config.apiKey)) {
      throw new Error(
        "[Tertaut SDK] apiKey wajib diisi dengan format tt_live_... / tt_test_... / tt_secret_... atau mp_live_... / mp_test_..."
      );
    }
    const isSecretOrMpKey =
      config.apiKey.startsWith("tt_secret_") || config.apiKey.startsWith("mp_");
    if (!isSecretOrMpKey && !config.appId) {
      throw new Error("[Tertaut SDK] appId is required.");
    }
    if (!config.baseUrl || !/^https?:\/\/\S+$/.test(config.baseUrl)) {
      throw new Error(
        "[Tertaut SDK] baseUrl wajib diisi, mis. https://tertaut.com atau URL sandbox/staging."
      );
    }

    this.apiKey = config.apiKey;
    this.appId = config.appId || "";
    this.baseUrl = config.baseUrl.replace(/\/+$/, "");
    this.environment = config.apiKey.startsWith("tt_secret_")
      ? "server"
      : config.apiKey.startsWith("tt_live_") || config.apiKey.startsWith("mp_live_")
        ? "production"
        : "sandbox";
    this.timeoutMs = config.timeoutMs || 15_000;

    this.licensing = new LicensingModule(this.executor());
    this.payments = new PaymentsModule(this.executor());
    this.s2s = new S2SModule(this.executor());
  }

  /**
   * Verifikasi signature HMAC-SHA256 webhook secara universal (Web Crypto API).
   * Bekerja di Node.js, Bun, Deno, dan browser tanpa dependensi pihak ketiga.
   */
  public static async verifyWebhookSignature(
    rawBody: string,
    signatureHeader: string,
    secret: string
  ): Promise<boolean> {
    return verifyWebhookSignature(rawBody, signatureHeader, secret);
  }

  /**
   * Helper internal untuk HTTP request dengan batas timeout.
   * Mengembalikan `Response` mentah — dipakai modul yang butuh akses stream (SSE).
   */
  private async request(path: string, init?: RequestInit): Promise<Response> {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), this.timeoutMs);
    const onCallerAbort = () => controller.abort();
    if (init?.signal) {
      if (init.signal.aborted) {
        clearTimeout(timer);
        controller.abort();
      } else {
        init.signal.addEventListener("abort", onCallerAbort, { once: true });
      }
    }
    try {
      const res = await fetch(`${this.baseUrl}${path}`, {
        ...init,
        signal: controller.signal,
      });
      return res;
    } finally {
      clearTimeout(timer);
      if (init?.signal) {
        init.signal.removeEventListener("abort", onCallerAbort);
      }
    }
  }

  /**
   * HTTP request + parse JSON. Melempar subclass `TertautError` yang sesuai
   * bila server merespons status >= 400, sehingga consumer bisa melakukan
   * branching via `instanceof` alih-alih memeriksa bentuk payload manual.
   *
   * Respons 2xx tetap dikembalikan apa adanya, termasuk yang berisi
   * `valid:false` atau `success:false` — status tersebut adalah jawaban
   * bisnis yang sah, bukan kegagalan transport.
   */
  private async requestJson<T = any>(path: string, init?: RequestInit): Promise<T> {
    const res = await this.request(path, init);

    let payload: any;
    try {
      const text = await res.text();
      payload = text ? JSON.parse(text) : undefined;
    } catch {
      payload = undefined;
    }

    if (!res.ok) {
      throw createTertautError(res.status, payload, { path, statusText: res.statusText });
    }
    return payload as T;
  }

  /**
   * Paket kontekstual yang dibagi ke seluruh modul.
   * Dibuat ulang per modul karena setiap modul menambah header sendiri
   * (mis. `Authorization` untuk S2S).
   */
  private executor(): TertautExecutor {
    return {
      request: this.request.bind(this),
      requestJson: this.requestJson.bind(this),
      appId: this.appId,
      baseUrl: this.baseUrl,
      apiKey: this.apiKey,
    };
  }

  /**
   * Modul Checkout: MoR Engine Dynamic Checkout Session & Redirect.
   */
  public async checkout(options: CheckoutOptions): Promise<CheckoutResult> {
    return executeCheckout(this.executor(), options);
  }

  /**
   * Cek status pembayaran transaksi MoR dengan atau tanpa ticket HMAC.
   */
  public async getPaymentStatus(
    transactionId: string,
    ticket?: string
  ): Promise<CheckoutStatusResult> {
    return getPaymentStatus(this.executor(), transactionId, ticket);
  }

  /**
   * Validasi kode kupon diskon sebelum checkout.
   */
  public async validateCoupon(options: ValidateCouponOptions): Promise<ValidateCouponResult> {
    return validateCoupon(this.executor(), options);
  }

  /**
   * Ambil daftar kanal pembayaran aktif yang didukung (QRIS, VA Bank, Retail, E-Wallet).
   */
  public async getPaymentChannels(): Promise<PaymentChannelsResult> {
    return getPaymentChannels(this.executor());
  }

  /**
   * Simulasikan hasil pembayaran (PAID, FAILED, atau EXPIRED) untuk transaksi Sandbox.
   */
  public async simulateSandboxPayment(
    transactionId: string,
    ticket: string,
    options?: { scenario?: "PAID" | "FAILED" | "EXPIRED"; failureReason?: string }
  ) {
    return simulateSandboxPayment(this.executor(), transactionId, ticket, options);
  }

  /**
   * Ambil profil Customer 360 beserta active entitlements, credit balance, dan lisensi terikat.
   */
  public async getCustomerInfo(emailOrId: string): Promise<{
    customer: { id?: string; email: string; externalUserId?: string; name?: string; appId: string };
    entitlements: Array<{
      id: string;
      entitlementId: string;
      key: string;
      name: string;
      status: string;
      expiresAt?: string | null;
      graceUntil?: string | null;
    }>;
    licenses: Array<{
      id: string;
      licenseKey: string;
      status: string;
      licenseType: string;
      maxSeats: number;
      usedSeats: number;
    }>;
    creditBalance: number;
  }> {
    return this.requestJson(`/v1/customers/${encodeURIComponent(emailOrId.trim())}/entitlements`, {
      method: "GET",
      headers: {
        "x-tertaut-api-key": this.apiKey,
      },
    });
  }

  /**
   * Cek apakah customer memiliki entitlement aktif tertentu (ala RevenueCat).
   */
  public async hasEntitlement(emailOrId: string, entitlementKey: string): Promise<boolean> {
    const info = await this.getCustomerInfo(emailOrId);
    const target = entitlementKey.trim().toLowerCase();
    return (info.entitlements || []).some(
      (e) =>
        e.key.toLowerCase() === target && (e.status === "ACTIVE" || e.status === "GRACE_PERIOD")
    );
  }
}

export default Tertaut;
