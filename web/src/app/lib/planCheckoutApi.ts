import QRCode from "qrcode";
import { apiJson } from "./api";
import { PLAN_CHECKOUT_META, type PlanCheckoutModalState } from "./planCheckoutTypes";

export function buildRegionModalState(planTier: string): PlanCheckoutModalState {
  const meta = PLAN_CHECKOUT_META[planTier] || {
    label: planTier,
    amountIdr: 0,
    amountUsdCents: 0,
  };
  return {
    open: true,
    step: "region",
    planTier,
    label: meta.label,
    amountIdr: meta.amountIdr,
    amountUsdCents: meta.amountUsdCents,
    method: "qris",
    bankCode: "BNI",
    channelCode: "OVO",
    paid: false,
  };
}

export function buildErrorModalState(
  prev: PlanCheckoutModalState | null,
  planTier: string,
  method: PlanCheckoutModalState["method"],
  bankCode: string,
  channelCode: string,
  errorMsg: string
): PlanCheckoutModalState {
  const fb = PLAN_CHECKOUT_META[planTier] || { label: planTier, amountIdr: 0, amountUsdCents: 0 };
  return {
    open: true,
    step: method === "polar" ? "global" : "local",
    planTier,
    label: prev?.label || fb.label,
    amountIdr: prev?.amountIdr || fb.amountIdr,
    amountUsdCents: prev?.amountUsdCents || fb.amountUsdCents,
    method,
    bankCode,
    channelCode,
    paid: false,
    errorMsg,
  };
}

export async function createPlanCheckoutSession(params: {
  planTier: string;
  method: PlanCheckoutModalState["method"];
  bankCode: string;
  channelCode: string;
  phoneNumber?: string;
}): Promise<{ sandboxInstant: boolean; state?: PlanCheckoutModalState }> {
  const { planTier, method, bankCode, channelCode, phoneNumber } = params;
  const res = await apiJson<any>("/v1/account/plan/checkout", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      planTier,
      paymentMethod: method,
      bankCode,
      channelCode,
      phoneNumber: method === "ewallet" ? phoneNumber : undefined,
    }),
  });
  if (res?.mode === "sandbox_instant") {
    return { sandboxInstant: true };
  }
  let qrDataUrl = "";
  if (res?.mode === "qris" && res?.qrString) {
    qrDataUrl = await QRCode.toDataURL(res.qrString, { width: 360, margin: 1 });
  }
  const modeMismatch =
    res?.mode &&
    res.mode !== method &&
    method !== "card" &&
    method !== "paylater" &&
    method !== "polar";

  return {
    sandboxInstant: false,
    state: {
      open: true,
      step: method === "polar" ? "global" : "local",
      planTier: res.planTier || planTier,
      label: res.label || planTier,
      amountIdr: Number(res.amountIdr || 0),
      amountUsdCents: res.amountUsdCents ? Number(res.amountUsdCents) : undefined,
      method,
      bankCode: res.bankCode || bankCode,
      channelCode: res.channelCode || res.retailOutlet || channelCode,
      qrId: res.qrId,
      qrString: res.qrString,
      qrDataUrl,
      vaId: res.vaId,
      accountNumber: res.accountNumber,
      actionUrl: res.actionUrl,
      paymentCode: res.paymentCode,
      retailOutlet: res.retailOutlet,
      checkoutUrl: res.checkoutUrl,
      referenceId: res.referenceId,
      sandboxMode: Boolean(res.sandboxMode),
      paid: false,
      errorMsg: modeMismatch
        ? "Backend belum di-restart dengan handler channel terbaru. Silakan restart server Rust Anda."
        : undefined,
    },
  };
}

export async function pollPlanCheckoutStatus(modal: PlanCheckoutModalState): Promise<boolean> {
  const params = new URLSearchParams({ planTier: modal.planTier });
  if (modal.method === "polar") params.set("provider", "polar");
  if (modal.qrId) params.set("qrId", modal.qrId);
  if (modal.vaId) params.set("vaId", modal.vaId);
  if (modal.referenceId) params.set("referenceId", modal.referenceId);
  const st = await apiJson<any>(`/v1/account/plan/checkout/status?${params.toString()}`);
  return Boolean(st?.paid);
}

export async function simulatePlanCheckoutPayment(modal: PlanCheckoutModalState) {
  return apiJson<any>("/v1/account/plan/checkout/simulate", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      planTier: modal.planTier,
      method: modal.method,
      qrId: modal.qrId,
      referenceId: modal.referenceId,
      amountIdr: modal.amountIdr,
      retailOutlet: modal.retailOutlet || modal.channelCode,
      paymentCode: modal.paymentCode,
    }),
  });
}
