import QRCode from "qrcode";
import { apiJson } from "./api";
import type { CheckoutProductMeta, LivePayState } from "./payCheckoutTypes";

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

export async function fetchLiveCheckoutStatus(transactionId: string, ticket: string) {
  const qs = new URLSearchParams({ ticket });
  return apiJson<any>(`/v1/checkout/status/${encodeURIComponent(transactionId)}?${qs.toString()}`);
}

export function createCheckoutStatusPoller(onPaid: (licenseKey: string) => void) {
  let timer: ReturnType<typeof setInterval> | null = null;
  function stop() {
    if (timer) {
      clearInterval(timer);
      timer = null;
    }
  }
  function start(transactionId: string, ticket: string) {
    stop();
    const check = async () => {
      try {
        const st = await fetchLiveCheckoutStatus(transactionId, ticket);
        if (st?.paymentStatus === "PAID" && st?.licenseKey) {
          stop();
          onPaid(st.licenseKey);
        }
      } catch {
        // ignore transient poll errors
      }
    };
    void check();
    timer = setInterval(check, 3000);
  }
  return { start, stop };
}

export async function processCheckoutSession(payload: Record<string, any>): Promise<{
  redirectUrl: string;
  licenseKey: string;
  livePayment?: LivePayState;
}> {
  const session = await apiJson<any>("/v1/checkout/session", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  if (session.checkoutUrl) {
    return { redirectUrl: session.checkoutUrl as string, licenseKey: "" };
  }
  if (session.mode === "live") {
    const qrDataUrl = session.qrString
      ? await QRCode.toDataURL(session.qrString, { width: 320, margin: 1 })
      : "";
    return {
      redirectUrl: "",
      licenseKey: "",
      livePayment: {
        transactionId: session.transactionId,
        ticket: session.ticket,
        paymentMethod: session.paymentMethod || "qris",
        amountCents: Number(session.amountCents || 0),
        currency: session.currency === "USD" ? "USD" : "IDR",
        qrDataUrl,
        bankCode: session.bankCode,
        accountNumber: session.accountNumber,
      },
    };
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
