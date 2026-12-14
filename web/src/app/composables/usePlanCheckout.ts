import { onUnmounted, ref } from "vue";
import QRCode from "qrcode";
import { useI18n } from "./useI18n";
import { apiJson, extractApiError } from "../lib/api";
import type { PlanCheckoutModalState } from "../lib/planCheckoutTypes";
export type { PlanCheckoutModalState };

export function usePlanCheckout(
  onToast: (msg: string, variant?: "success" | "error") => void,
  onPlanUpdated: () => void
) {
  const switchingPlan = ref(false);
  const checkoutModal = ref<PlanCheckoutModalState | null>(null);
  const checkoutBusy = ref(false);
  const ewalletPhone = ref("081234567890");
  let pollTimer: ReturnType<typeof setInterval> | null = null;

  function stopPolling() {
    if (pollTimer) {
      clearInterval(pollTimer);
      pollTimer = null;
    }
  }

  onUnmounted(stopPolling);

  function closeCheckoutModal() {
    stopPolling();
    checkoutModal.value = null;
  }

  async function startPlanCheckout(
    planTier: string,
    method: PlanCheckoutModalState["method"] = "qris",
    subCode?: string
  ) {
    switchingPlan.value = true;
    checkoutBusy.value = true;
    stopPolling();
    const bankCode = method === "va" ? subCode || "BNI" : checkoutModal.value?.bankCode || "BNI";
    const channelCode =
      method === "ewallet"
        ? subCode || "OVO"
        : method === "otc"
          ? subCode || "ALFAMART"
          : checkoutModal.value?.channelCode || "OVO";
    try {
      const res = await apiJson<any>("/v1/account/plan/checkout", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          planTier,
          paymentMethod: method,
          bankCode,
          channelCode,
          phoneNumber: method === "ewallet" ? ewalletPhone.value.trim() : undefined,
        }),
      });
      if (res?.mode === "sandbox_instant") {
        onToast(`Paket akun diperbarui ke ${planTier.toUpperCase()} (TEST)`);
        onPlanUpdated();
        checkoutModal.value = null;
        return;
      }
      let qrDataUrl = "";
      if (res?.mode === "qris" && res?.qrString) {
        qrDataUrl = await QRCode.toDataURL(res.qrString, { width: 240, margin: 2 });
      }
      const modeMismatch =
        res?.mode &&
        res.mode !== method &&
        method !== "card" &&
        method !== "paylater" &&
        method !== "polar";

      checkoutModal.value = {
        open: true,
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
      };

      pollTimer = setInterval(async () => {
        if (!checkoutModal.value || checkoutModal.value.paid) {
          stopPolling();
          return;
        }
        try {
          const params = new URLSearchParams({ planTier: checkoutModal.value.planTier });
          if (checkoutModal.value.method === "polar") params.set("provider", "polar");
          if (checkoutModal.value.qrId) params.set("qrId", checkoutModal.value.qrId);
          if (checkoutModal.value.vaId) params.set("vaId", checkoutModal.value.vaId);
          if (checkoutModal.value.referenceId)
            params.set("referenceId", checkoutModal.value.referenceId);
          const st = await apiJson<any>(`/v1/account/plan/checkout/status?${params.toString()}`);
          if (st?.paid) {
            stopPolling();
            if (checkoutModal.value) checkoutModal.value.paid = true;
            onToast(`Pembayaran berhasil! Paket aktif: ${checkoutModal.value?.label}`);
            onPlanUpdated();
          }
        } catch {
          // ignore transient poll errors
        }
      }, 3000);
    } catch (e: any) {
      const errMsg = extractApiError(e?.message, "Gagal membuat sesi checkout");
      const fallbackMap: Record<
        string,
        { label: string; amountIdr: number; amountUsdCents: number }
      > = {
        starter: { label: "Tertaut Starter ($9/bln)", amountIdr: 149_000, amountUsdCents: 900 },
        indie_pro: {
          label: "Tertaut Indie / Pro ($29/bln)",
          amountIdr: 479_000,
          amountUsdCents: 2900,
        },
        scale: { label: "Tertaut Scale ($99/bln)", amountIdr: 1_599_000, amountUsdCents: 9900 },
        enterprise: {
          label: "Tertaut Enterprise ($399/bln)",
          amountIdr: 6_399_000,
          amountUsdCents: 39900,
        },
      };
      const fb = fallbackMap[planTier] || { label: planTier, amountIdr: 0, amountUsdCents: 0 };
      checkoutModal.value = {
        open: true,
        planTier,
        label: checkoutModal.value?.label || fb.label,
        amountIdr: checkoutModal.value?.amountIdr || fb.amountIdr,
        amountUsdCents: checkoutModal.value?.amountUsdCents || fb.amountUsdCents,
        method,
        bankCode,
        channelCode,
        paid: false,
        errorMsg: errMsg,
      };
      onToast(errMsg, "error");
    } finally {
      switchingPlan.value = false;
      checkoutBusy.value = false;
    }
  }

  async function simulateModalPayment() {
    if (!checkoutModal.value) return;
    checkoutBusy.value = true;
    try {
      const res = await apiJson<any>("/v1/account/plan/checkout/simulate", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          planTier: checkoutModal.value.planTier,
          method: checkoutModal.value.method,
          qrId: checkoutModal.value.qrId,
          referenceId: checkoutModal.value.referenceId,
          amountIdr: checkoutModal.value.amountIdr,
          retailOutlet: checkoutModal.value.retailOutlet || checkoutModal.value.channelCode,
          paymentCode: checkoutModal.value.paymentCode,
        }),
      });
      if (res?.paid) {
        stopPolling();
        checkoutModal.value.paid = true;
        onToast(`Pembayaran berhasil! Paket aktif: ${checkoutModal.value.label}`);
        onPlanUpdated();
      } else if (res?.awaitingWebhook) {
        onToast(res?.message || "Simulasi dikirim. Menunggu konfirmasi webhook...");
      }
    } catch (e: any) {
      onToast(extractApiError(e?.message, "Simulasi gagal"), "error");
    } finally {
      checkoutBusy.value = false;
    }
  }

  async function selectPlan(planTier: string) {
    if (planTier === "free") {
      switchingPlan.value = true;
      try {
        await apiJson("/v1/account/plan", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ planTier }),
        });
        onToast("Paket akun diperbarui ke FREE");
        onPlanUpdated();
      } catch (e: any) {
        onToast(extractApiError(e?.message, "Gagal memperbarui paket"), "error");
      } finally {
        switchingPlan.value = false;
      }
      return;
    }
    const { locale } = useI18n();
    const tz = Intl.DateTimeFormat().resolvedOptions().timeZone || "";
    const isIndonesianTz = ["Asia/Jakarta", "Asia/Makassar", "Asia/Jayapura"].includes(tz);
    const defaultMethod: PlanCheckoutModalState["method"] =
      locale.value === "en" || !isIndonesianTz ? "polar" : "qris";
    await startPlanCheckout(planTier, defaultMethod);
  }

  return {
    switchingPlan,
    checkoutModal,
    checkoutBusy,
    ewalletPhone,
    closeCheckoutModal,
    startPlanCheckout,
    simulateModalPayment,
    selectPlan,
  };
}
