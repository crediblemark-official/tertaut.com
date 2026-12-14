import { onUnmounted, ref } from "vue";
import { apiJson, extractApiError } from "../lib/api";
import { usePolarEmbed } from "../lib/polarEmbed";
import {
  buildErrorModalState,
  buildRegionModalState,
  createPlanCheckoutSession,
  pollPlanCheckoutStatus,
  simulatePlanCheckoutPayment,
} from "../lib/planCheckoutApi";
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
  const { embedBusy, openPolarEmbed } = usePolarEmbed();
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

  function backToRegion() {
    stopPolling();
    if (!checkoutModal.value) return;
    checkoutModal.value = { ...checkoutModal.value, step: "region", errorMsg: undefined };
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
      const result = await createPlanCheckoutSession({
        planTier,
        method,
        bankCode,
        channelCode,
        phoneNumber: ewalletPhone.value.trim(),
      });
      if (result.sandboxInstant) {
        onToast(`Paket akun diperbarui ke ${planTier.toUpperCase()} (SANDBOX)`);
        onPlanUpdated();
        checkoutModal.value = null;
        return;
      }
      checkoutModal.value = result.state ?? null;

      if (method === "polar" && checkoutModal.value?.checkoutUrl) {
        try {
          await openPolarEmbed(checkoutModal.value.checkoutUrl);
        } catch (embedErr: any) {
          if (checkoutModal.value) {
            checkoutModal.value.errorMsg = extractApiError(
              embedErr?.message,
              "Gagal membuka Polar Embedded Checkout"
            );
          }
        }
      }

      pollTimer = setInterval(async () => {
        if (!checkoutModal.value || checkoutModal.value.paid) {
          stopPolling();
          return;
        }
        try {
          if (await pollPlanCheckoutStatus(checkoutModal.value)) {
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
      checkoutModal.value = buildErrorModalState(
        checkoutModal.value,
        planTier,
        method,
        bankCode,
        channelCode,
        errMsg
      );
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
      const res = await simulatePlanCheckoutPayment(checkoutModal.value);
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
    stopPolling();
    checkoutModal.value = buildRegionModalState(planTier);
  }

  return {
    switchingPlan,
    checkoutModal,
    checkoutBusy,
    embedBusy,
    ewalletPhone,
    closeCheckoutModal,
    backToRegion,
    startPlanCheckout,
    simulateModalPayment,
    selectPlan,
  };
}
