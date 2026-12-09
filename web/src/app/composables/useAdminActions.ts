import type { Ref } from "vue";
import { apiJson } from "../lib/api";

export interface AdminActionDeps {
  busyId: Ref<string | null>;
  savingSettings: Ref<boolean>;
  disburseTarget: Ref<any | null>;
  platformSettings: Ref<{
    morFeeBps: number;
    minPayoutIdr: number;
    autoHoldFlaggedPayout: boolean;
  }>;
  planDrafts: Ref<Record<string, string>>;
  statusDrafts: Ref<Record<string, string>>;
  t: (k: string) => string;
  showToast: (m: string, v?: "success" | "error") => void;
  loadAll: () => Promise<void>;
}

export function useAdminActions(d: AdminActionDeps) {
  async function runBusy(id: string, fn: () => Promise<void>) {
    d.busyId.value = id;
    try {
      await fn();
    } catch (err: any) {
      d.showToast(err?.message || d.t("common.errorGeneric"), "error");
    } finally {
      d.busyId.value = null;
    }
  }

  const disbursePayout = (payload: {
    payoutId: string;
    bankCode: string;
    accountHolderName: string;
    accountNumber: string;
    description: string;
  }) =>
    runBusy(payload.payoutId, async () => {
      await apiJson(`/v1/admin/payouts/${payload.payoutId}/disburse`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          bankCode: payload.bankCode || undefined,
          accountHolderName: payload.accountHolderName || undefined,
          accountNumber: payload.accountNumber || undefined,
          description: payload.description || undefined,
        }),
      });
      d.disburseTarget.value = null;
      d.showToast("Pencairan dana diproses");
      await d.loadAll();
    });

  const rejectPayout = async (id: string) => {
    const reason = window.prompt(d.t("admin.rejectPrompt"), d.t("admin.rejectDefaultReason"));
    if (reason === null) return;
    await runBusy(id, async () => {
      await apiJson(`/v1/admin/payouts/${id}/reject`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ reason }),
      });
      d.showToast("Penarikan dana ditolak");
      await d.loadAll();
    });
  };

  const saveBuilderPlan = (id: string) =>
    runBusy(id, async () => {
      await apiJson(`/v1/admin/builders/${id}/plan`, {
        method: "PATCH",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ planTier: d.planDrafts.value[id] || "free" }),
      });
      d.showToast("Paket vendor diperbarui");
      await d.loadAll();
    });

  const moderateBuilder = (id: string) =>
    runBusy(id, async () => {
      await apiJson(`/v1/admin/builders/${id}/moderation`, {
        method: "PATCH",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ accountStatus: d.statusDrafts.value[id] || "ACTIVE" }),
      });
      d.showToast("Status akun vendor diperbarui");
      await d.loadAll();
    });

  const refundTransaction = (id: string, reason: string) =>
    runBusy(id, async () => {
      await apiJson(`/v1/admin/transactions/${id}/refund`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ reason }),
      });
      d.showToast("Transaksi di-refund & lisensi terkait dicabut");
      await d.loadAll();
    });

  const savePlatformSettings = async (payload: typeof d.platformSettings.value) => {
    d.savingSettings.value = true;
    try {
      const res = await apiJson<{ settings: typeof d.platformSettings.value }>(
        "/v1/admin/settings",
        {
          method: "PATCH",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(payload),
        }
      );
      if (res?.settings) d.platformSettings.value = res.settings;
      d.showToast("Pengaturan platform disimpan");
    } catch (err: any) {
      d.showToast(err?.message || d.t("common.errorGeneric"), "error");
    } finally {
      d.savingSettings.value = false;
    }
  };

  const moderateProduct = (appId: string, status: "ACTIVE" | "SUSPENDED") =>
    runBusy(appId, async () => {
      await apiJson(`/v1/admin/products/${encodeURIComponent(appId)}/moderation`, {
        method: "PATCH",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ status }),
      });
      d.showToast(`Produk diubah ke ${status}`);
      await d.loadAll();
    });

  const retryWebhook = (deliveryId: string) =>
    runBusy(deliveryId, async () => {
      await apiJson(`/v1/admin/webhooks/${encodeURIComponent(deliveryId)}/retry`, {
        method: "POST",
      });
      d.showToast("Webhook dijadwalkan ulang");
      await d.loadAll();
    });

  const createPlatformCoupon = (payload: {
    code: string;
    discountType: string;
    discountValue: number;
    maxRedemptions?: number;
  }) =>
    runBusy("create_coupon", async () => {
      await apiJson("/v1/admin/coupons", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
      });
      d.showToast("Kupon promo SaaS dibuat");
      await d.loadAll();
    });

  const deletePlatformCoupon = (id: string) =>
    runBusy(id, async () => {
      await apiJson(`/v1/admin/coupons/${encodeURIComponent(id)}`, { method: "DELETE" });
      d.showToast("Kupon dihapus");
      await d.loadAll();
    });

  return {
    disbursePayout,
    rejectPayout,
    saveBuilderPlan,
    moderateBuilder,
    refundTransaction,
    savePlatformSettings,
    moderateProduct,
    retryWebhook,
    createPlatformCoupon,
    deletePlatformCoupon,
  };
}
