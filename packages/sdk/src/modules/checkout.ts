/**
 * Modul Checkout: Dynamic Checkout Session & Redirect (MoR Engine).
 */

import type {
  TertautExecutor,
  CheckoutOptions,
  CheckoutResult,
  CheckoutStatusResult,
  ValidateCouponOptions,
  ValidateCouponResult,
  PaymentChannelsResult,
} from "../types";

type RequestExecutor = TertautExecutor;

export async function executeCheckout(
  executor: RequestExecutor,
  options: CheckoutOptions
): Promise<CheckoutResult> {
  if (!options || typeof options !== "object") {
    throw new Error("[Tertaut SDK] options is required for checkout.");
  }
  if (!options.customerEmail && !options.buyerEmail) {
    throw new Error("[Tertaut SDK] customerEmail is required for checkout.");
  }
  if (!executor.appId && !options.appSlug && !options.slug) {
    throw new Error(
      "[Tertaut SDK] appId is required for checkout session (or specify appSlug/slug)."
    );
  }

  const headers: Record<string, string> = { "Content-Type": "application/json" };
  if (executor.apiKey && executor.apiKey !== "tt_test_client") {
    headers["x-tertaut-api-key"] = executor.apiKey;
  }

  const data = await executor.requestJson<CheckoutResult>("/v1/checkout/session", {
    method: "POST",
    headers,
    body: JSON.stringify({
      appId: executor.appId || options.appSlug || options.slug,
      customerEmail: options.customerEmail || options.buyerEmail,
      priceId: (options as any).priceId,
      currency: (options as any).currency,
      quantity: (options as any).quantity ?? 1,
      customAmount: options.customAmount ?? options.amount,
      couponCode: options.couponCode,
      paymentMethod: options.preferredPaymentChannel || options.paymentGateway,
      overrideAmountCents: (options as any).overrideAmountCents,
      testMode: options.testMode,
    }),
  });

  const shouldAutoRedirect = options.autoRedirect !== false;
  const checkoutUrl = data.checkoutUrl || data.redirectUrl || "";
  if (shouldAutoRedirect && typeof window !== "undefined" && checkoutUrl) {
    window.location.href = checkoutUrl;
  }
  return { ...data, checkoutUrl };
}

export async function getPaymentStatus(
  executor: RequestExecutor,
  transactionId: string,
  ticket?: string
): Promise<CheckoutStatusResult> {
  if (!transactionId || !transactionId.trim()) {
    throw new Error("[Tertaut SDK] transactionId is required for getPaymentStatus.");
  }
  const qs = ticket && ticket.trim() ? `?ticket=${encodeURIComponent(ticket.trim())}` : "";
  return executor.requestJson<CheckoutStatusResult>(
    `/v1/checkout/status/${encodeURIComponent(transactionId.trim())}${qs}`
  );
}

export async function validateCoupon(
  executor: RequestExecutor,
  options: ValidateCouponOptions
): Promise<ValidateCouponResult> {
  if (!options || !options.couponCode) {
    throw new Error("[Tertaut SDK] couponCode is required to validate coupon.");
  }
  return executor.requestJson<ValidateCouponResult>("/v1/checkout/validate-coupon", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      appId: options.appId || executor.appId || options.slug,
      priceId: (options as any).priceId,
      code: options.couponCode,
      currency: (options as any).currency,
      quantity: (options as any).quantity ?? 1,
    }),
  });
}

export async function getPaymentChannels(
  executor: RequestExecutor
): Promise<PaymentChannelsResult> {
  if (!executor.appId) {
    throw new Error("[Tertaut SDK] appId is required to fetch checkout product & channels.");
  }
  return executor.requestJson<PaymentChannelsResult>(
    `/v1/checkout/product/${encodeURIComponent(executor.appId)}`
  );
}

export async function simulateSandboxPayment(
  executor: RequestExecutor,
  transactionId: string,
  _ticket: string,
  options?: {
    scenario?: "PAID" | "FAILED" | "EXPIRED";
    failureReason?: string;
    customerEmail?: string;
    priceId?: string;
  }
): Promise<{
  success: boolean;
  paymentStatus: "PAID" | "PENDING" | "EXPIRED" | "FAILED";
  licenseKey?: string | null;
  failureReason?: string;
  message?: string;
}> {
  if (!executor.appId) {
    throw new Error("[Tertaut SDK] appId is required to complete sandbox checkout.");
  }
  const res = await executor.requestJson<{ ok: boolean; licenseKey?: string }>(
    "/v1/checkout/complete",
    {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: executor.appId,
        priceId: options?.priceId || transactionId,
        customerEmail: options?.customerEmail || "sandbox@tertaut.local",
      }),
    }
  );
  return {
    success: Boolean(res.ok),
    paymentStatus: res.ok ? "PAID" : "FAILED",
    licenseKey: res.licenseKey ?? null,
  };
}
