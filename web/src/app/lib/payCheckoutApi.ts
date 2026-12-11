import { apiJson } from "./api";
import type { CheckoutProductMeta } from "./payCheckoutTypes";

export async function fetchCheckoutProductMeta(targetAppId: string) {
  return apiJson<CheckoutProductMeta>(`/v1/checkout/product/${encodeURIComponent(targetAppId)}`);
}

export async function resolveCustomDomainAppId(): Promise<string> {
  try {
    const res = await fetch("/v1/portal/branding");
    if (!res.ok) return "";
    const branding = await res.json();
    if (branding?.customDomain && typeof branding.appId === "string") {
      return branding.appId;
    }
  } catch {
    // ignore custom domain branding fallback error
  }
  return "";
}

export async function validateCheckoutCoupon(payload: {
  appId: string;
  priceId?: string;
  code: string;
  currency: "IDR" | "USD";
  quantity: number;
  customAmount?: number;
}) {
  return apiJson<any>("/v1/checkout/validate-coupon", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
}

export async function processCheckoutSession(payload: Record<string, any>) {
  const session = await apiJson<any>("/v1/checkout/session", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  if (session.mode === "live" && session.checkoutUrl) {
    return { redirectUrl: session.checkoutUrl as string, licenseKey: "" };
  }
  if (session.mode === "sandbox") {
    const completed = await apiJson<any>("/v1/checkout/complete", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        ...payload,
        testMode: true,
        transactionId: session.transactionId,
        ticket: session.ticket,
      }),
    });
    return { redirectUrl: "", licenseKey: (completed.licenseKey || "") as string };
  }
  throw new Error("Mode checkout tidak didukung");
}
