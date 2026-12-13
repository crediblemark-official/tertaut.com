import { computed, onMounted, ref } from "vue";
import type { AdminTab } from "../lib/dashboardNav";
import { DEFAULT_XENDIT_FEE_SCHEDULE } from "../lib/xenditFeeTypes";
import { apiJson } from "../lib/api";
import { authClient } from "../lib/auth";
import { useAdminActions } from "./useAdminActions";
import { useI18n } from "./useI18n";

export function useAdminPanel() {
  const { t } = useI18n();
  const activeTab = ref<AdminTab>("payouts");
  const mobileSidebarOpen = ref(false);
  const sidebarCollapsed = ref(false);
  const loading = ref(true);
  const forbidden = ref(false);
  const busyId = ref<string | null>(null);
  const statusFilter = ref("ALL");
  const userEmail = ref("");
  const disburseTarget = ref<any | null>(null);
  const toast = ref<{ message: string; variant: "success" | "error" } | null>(null);

  const overview = ref({
    buildersCount: 0,
    productsCount: 0,
    activeLicensesCount: 0,
    pendingPayoutsCount: 0,
    pendingPayoutsCents: 0,
    totalGrossCents: 0,
    totalPlatformFeeCents: 0,
    sandboxMode: false,
    auditLogs: [] as any[],
  });
  const payouts = ref<any[]>([]);
  const builders = ref<any[]>([]);
  const transactions = ref<any[]>([]);
  const adminProducts = ref<any[]>([]);
  const webhookDeliveries = ref<any[]>([]);
  const platformCoupons = ref<any[]>([]);
  const txSearch = ref("");
  const txTrack = ref("ALL");
  const txDays = ref("ALL");
  const webhookStatus = ref("ALL");
  const planDrafts = ref<Record<string, string>>({});
  const statusDrafts = ref<Record<string, string>>({});
  const platformSettings = ref({
    morFeeBps: 300,
    minPayoutIdr: 50000,
    autoHoldFlaggedPayout: true,
    xenditFeeSchedule: structuredClone(DEFAULT_XENDIT_FEE_SCHEDULE),
  });
  const savingSettings = ref(false);

  const headerTitle = computed(() => {
    const map: Record<AdminTab, string> = {
      payouts: t("admin.tabPayouts"),
      managed_payments: t("admin.tabManagedPayments"),
      transactions: t("admin.tabTransactions"),
      products: t("admin.tabProducts"),
      builders: t("admin.tabBuilders"),
      webhooks: t("admin.tabWebhooks"),
      coupons: t("admin.tabCoupons"),
      audit: t("admin.tabAudit"),
      settings: t("admin.tabSettings"),
    };
    return `${t("status.adminBadge")} · ${map[activeTab.value]}`;
  });

  const filteredTransactions = computed(() => {
    const q = txSearch.value.trim().toLowerCase();
    const daysNum = txDays.value === "ALL" ? null : Number(txDays.value);
    const cutoff = daysNum ? Date.now() - daysNum * 86_400_000 : null;
    return transactions.value.filter((tx) => {
      if (txTrack.value !== "ALL" && tx.track !== txTrack.value) return false;
      if (cutoff && new Date(tx.createdAt).getTime() < cutoff) return false;
      if (!q) return true;
      return [tx.productName, tx.customerEmail, tx.licenseKey, tx.appId, tx.provider].some((v) =>
        String(v || "")
          .toLowerCase()
          .includes(q)
      );
    });
  });

  const filteredWebhooks = computed(() =>
    webhookStatus.value === "ALL"
      ? webhookDeliveries.value
      : webhookDeliveries.value.filter((d) => d.status === webhookStatus.value)
  );

  const filteredPayouts = computed(() =>
    statusFilter.value === "ALL"
      ? payouts.value
      : payouts.value.filter((p) => p.status === statusFilter.value)
  );

  function showToast(message: string, variant: "success" | "error" = "success") {
    toast.value = { message, variant };
    setTimeout(() => {
      if (toast.value?.message === message) toast.value = null;
    }, 3500);
  }

  async function loadAll() {
    loading.value = true;
    forbidden.value = false;
    try {
      const me = await apiJson<{ isAdmin: boolean; email?: string }>("/v1/admin/me");
      userEmail.value = me.email || "";
      if (!me.isAdmin) {
        forbidden.value = true;
        return;
      }
      const [ov, py, bd, txRes, setRes, prodRes, whRes, cpnRes] = await Promise.all([
        apiJson<typeof overview.value>("/v1/admin/overview"),
        apiJson<{ payouts: any[] }>("/v1/admin/payouts"),
        apiJson<{ builders: any[] }>("/v1/admin/builders"),
        apiJson<{ transactions: any[] }>("/v1/admin/transactions"),
        apiJson<{ settings: typeof platformSettings.value }>("/v1/admin/settings"),
        apiJson<{ products: any[] }>("/v1/admin/products"),
        apiJson<{ deliveries: any[] }>("/v1/admin/webhooks"),
        apiJson<{ coupons: any[] }>("/v1/admin/coupons"),
      ]);
      overview.value = ov;
      payouts.value = py.payouts || [];
      builders.value = bd.builders || [];
      transactions.value = txRes.transactions || [];
      adminProducts.value = prodRes.products || [];
      webhookDeliveries.value = whRes.deliveries || [];
      platformCoupons.value = cpnRes.coupons || [];
      if (setRes?.settings) {
        platformSettings.value = {
          ...setRes.settings,
          xenditFeeSchedule:
            setRes.settings.xenditFeeSchedule || structuredClone(DEFAULT_XENDIT_FEE_SCHEDULE),
        };
      }
      for (const b of builders.value) {
        planDrafts.value[b.id] = b.planTier || "free";
        statusDrafts.value[b.id] = b.accountStatus || "ACTIVE";
      }
    } catch (err: any) {
      if (err?.status === 403) forbidden.value = true;
      else showToast(err?.message || t("common.errorGeneric"), "error");
    } finally {
      loading.value = false;
    }
  }

  const openDisburseModal = (id: string) => {
    disburseTarget.value = payouts.value.find((p) => p.id === id) || null;
  };

  async function signOut() {
    await authClient.signOut();
    window.location.href = "/login/";
  }

  const actions = useAdminActions({
    busyId,
    savingSettings,
    disburseTarget,
    platformSettings,
    planDrafts,
    statusDrafts,
    t,
    showToast,
    loadAll,
  });

  onMounted(loadAll);

  return {
    t,
    activeTab,
    mobileSidebarOpen,
    sidebarCollapsed,
    loading,
    forbidden,
    busyId,
    statusFilter,
    userEmail,
    disburseTarget,
    toast,
    overview,
    builders,
    adminProducts,
    platformCoupons,
    txSearch,
    txTrack,
    txDays,
    webhookStatus,
    planDrafts,
    statusDrafts,
    platformSettings,
    savingSettings,
    headerTitle,
    filteredTransactions,
    filteredWebhooks,
    filteredPayouts,
    loadAll,
    openDisburseModal,
    signOut,
    ...actions,
  };
}
