<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import AppIcon from "../components/AppIcon.vue";
import AdminCouponsTab from "../components/admin/AdminCouponsTab.vue";
import AdminDisburseSheet from "../components/admin/AdminDisburseSheet.vue";
import AdminKpiRail from "../components/admin/AdminKpiRail.vue";
import AdminProductsTab from "../components/admin/AdminProductsTab.vue";
import AdminSettingsTab from "../components/admin/AdminSettingsTab.vue";
import AdminSidebar, { type AdminTab } from "../components/admin/AdminSidebar.vue";
import AdminTables from "../components/admin/AdminTables.vue";
import AdminTransactionsTab from "../components/admin/AdminTransactionsTab.vue";
import AdminWebhooksTab from "../components/admin/AdminWebhooksTab.vue";
import AppToast from "../components/common/AppToast.vue";
import DashboardHeader from "../components/dashboard/shell/DashboardHeader.vue";
import WorkspaceStatusBar from "../components/dashboard/shell/WorkspaceStatusBar.vue";
import { useI18n } from "../composables/useI18n";
import { apiJson } from "../lib/api";
import { authClient } from "../lib/auth";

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
const platformSettings = ref({ morFeeBps: 500, minPayoutIdr: 50000, autoHoldFlaggedPayout: true });
const savingSettings = ref(false);

const headerTitle = computed(() => {
  const map: Record<AdminTab, string> = {
    payouts: t("admin.tabPayouts"),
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
    if (setRes?.settings) platformSettings.value = setRes.settings;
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

function openDisburseModal(id: string) {
  disburseTarget.value = payouts.value.find((p) => p.id === id) || null;
}

async function disbursePayout(payload: {
  payoutId: string;
  bankCode: string;
  accountHolderName: string;
  accountNumber: string;
  description: string;
}) {
  busyId.value = payload.payoutId;
  try {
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
    disburseTarget.value = null;
    showToast("Pencairan dana diproses");
    await loadAll();
  } catch (err: any) {
    showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    busyId.value = null;
  }
}

async function rejectPayout(id: string) {
  const reason = window.prompt(t("admin.rejectPrompt"), t("admin.rejectDefaultReason"));
  if (reason === null) return;
  busyId.value = id;
  try {
    await apiJson(`/v1/admin/payouts/${id}/reject`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ reason }),
    });
    showToast("Penarikan dana ditolak");
    await loadAll();
  } catch (err: any) {
    showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    busyId.value = null;
  }
}

async function saveBuilderPlan(id: string) {
  busyId.value = id;
  try {
    await apiJson(`/v1/admin/builders/${id}/plan`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ planTier: planDrafts.value[id] || "free" }),
    });
    showToast("Paket vendor diperbarui");
    await loadAll();
  } catch (err: any) {
    showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    busyId.value = null;
  }
}

async function moderateBuilder(id: string) {
  busyId.value = id;
  try {
    await apiJson(`/v1/admin/builders/${id}/moderation`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ accountStatus: statusDrafts.value[id] || "ACTIVE" }),
    });
    showToast("Status akun vendor diperbarui");
    await loadAll();
  } catch (err: any) {
    showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    busyId.value = null;
  }
}

async function refundTransaction(id: string, reason: string) {
  busyId.value = id;
  try {
    await apiJson(`/v1/admin/transactions/${id}/refund`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ reason }),
    });
    showToast("Transaksi di-refund & lisensi terkait dicabut");
    await loadAll();
  } catch (err: any) {
    showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    busyId.value = null;
  }
}

async function savePlatformSettings(payload: typeof platformSettings.value) {
  savingSettings.value = true;
  try {
    const res = await apiJson<{ settings: typeof platformSettings.value }>("/v1/admin/settings", {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    if (res?.settings) platformSettings.value = res.settings;
    showToast("Pengaturan platform disimpan");
  } catch (err: any) {
    showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    savingSettings.value = false;
  }
}

async function moderateProduct(appId: string, status: "ACTIVE" | "SUSPENDED") {
  busyId.value = appId;
  try {
    await apiJson(`/v1/admin/products/${encodeURIComponent(appId)}/moderation`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ status }),
    });
    showToast(`Produk diubah ke ${status}`);
    await loadAll();
  } catch (err: any) {
    showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    busyId.value = null;
  }
}

async function retryWebhook(deliveryId: string) {
  busyId.value = deliveryId;
  try {
    await apiJson(`/v1/admin/webhooks/${encodeURIComponent(deliveryId)}/retry`, { method: "POST" });
    showToast("Webhook dijadwalkan ulang");
    await loadAll();
  } catch (err: any) {
    showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    busyId.value = null;
  }
}

async function createPlatformCoupon(payload: {
  code: string;
  discountType: string;
  discountValue: number;
  maxRedemptions?: number;
}) {
  busyId.value = "create_coupon";
  try {
    await apiJson("/v1/admin/coupons", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    showToast("Kupon promo SaaS dibuat");
    await loadAll();
  } catch (err: any) {
    showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    busyId.value = null;
  }
}

async function deletePlatformCoupon(id: string) {
  busyId.value = id;
  try {
    await apiJson(`/v1/admin/coupons/${encodeURIComponent(id)}`, { method: "DELETE" });
    showToast("Kupon dihapus");
    await loadAll();
  } catch (err: any) {
    showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    busyId.value = null;
  }
}

async function signOut() {
  await authClient.signOut();
  window.location.href = "/login/";
}

onMounted(loadAll);
</script>

<template>
  <div class="flex min-h-screen flex-col bg-canvas-app text-slate-950 antialiased">
    <div
      v-if="mobileSidebarOpen"
      @click="mobileSidebarOpen = false"
      class="fixed inset-0 z-30 bg-slate-950/30 lg:hidden"
    ></div>

    <div class="relative flex min-h-0 flex-1">
      <AdminSidebar
        :activeTab="activeTab"
        :mobileOpen="mobileSidebarOpen"
        :collapsed="sidebarCollapsed"
        :sandboxMode="overview.sandboxMode"
        :pendingCount="overview.pendingPayoutsCount"
        @toggleCollapse="sidebarCollapsed = !sidebarCollapsed"
        @selectTab="
          (tab) => {
            activeTab = tab;
            mobileSidebarOpen = false;
          }
        "
        @signOut="signOut"
      />

      <div class="flex min-w-0 flex-1 flex-col">
        <DashboardHeader
          :title="headerTitle"
          context="global"
          :showNewProductAction="false"
          @toggleMobileSidebar="mobileSidebarOpen = !mobileSidebarOpen"
          @openCmd="loadAll"
        />

        <main class="min-w-0 flex-1 divide-y-2 divide-slate-950 pb-16 lg:pb-6">
          <WorkspaceStatusBar
            :engineHealth="{ ok: !loading, version: '3', sandboxMode: overview.sandboxMode }"
            :userEmail="userEmail || 'admin'"
          />

          <div v-if="loading" class="p-8 text-center font-mono text-xs font-bold">
            {{ t("common.loading") }}
          </div>

          <div v-else-if="forbidden" class="p-6">
            <div class="border-2 border-slate-950 bg-surface p-6 wa-cta-offset">
              <h2 class="text-lg font-extrabold">{{ t("admin.forbiddenTitle") }}</h2>
              <p class="mt-2 text-sm text-slate-700">{{ t("admin.forbiddenDesc") }}</p>
              <a
                href="/dashboard/products"
                class="mt-4 inline-flex items-center gap-2 border-2 border-slate-950 bg-amber-400 px-4 py-2 text-xs font-extrabold wa-btn-neo"
                >{{ t("admin.backToDashboard") }}</a
              >
            </div>
          </div>

          <template v-else>
            <AdminKpiRail
              :buildersCount="overview.buildersCount"
              :productsCount="overview.productsCount"
              :activeLicensesCount="overview.activeLicensesCount"
              :pendingPayoutsCount="overview.pendingPayoutsCount"
              :pendingPayoutsCents="overview.pendingPayoutsCents"
              :totalGrossCents="overview.totalGrossCents"
              :totalPlatformFeeCents="overview.totalPlatformFeeCents"
              @openPayouts="activeTab = 'payouts'"
              @openTransactions="activeTab = 'transactions'"
            />

            <AdminTransactionsTab
              v-if="activeTab === 'transactions'"
              :transactions="filteredTransactions"
              :busyId="busyId"
              v-model:search="txSearch"
              v-model:trackFilter="txTrack"
              v-model:daysFilter="txDays"
              @refresh="loadAll"
              @refund="refundTransaction"
            />
            <AdminProductsTab
              v-else-if="activeTab === 'products'"
              :products="adminProducts"
              :busyId="busyId"
              @refresh="loadAll"
              @moderate="moderateProduct"
            />
            <AdminWebhooksTab
              v-else-if="activeTab === 'webhooks'"
              :deliveries="filteredWebhooks"
              v-model:statusFilter="webhookStatus"
              :busyId="busyId"
              @refresh="loadAll"
              @retry="retryWebhook"
            />
            <AdminCouponsTab
              v-else-if="activeTab === 'coupons'"
              :coupons="platformCoupons"
              :busyId="busyId"
              @create="createPlatformCoupon"
              @remove="deletePlatformCoupon"
            />
            <AdminSettingsTab
              v-else-if="activeTab === 'settings'"
              :settings="platformSettings"
              :saving="savingSettings"
              @save="savePlatformSettings"
            />
            <AdminTables
              v-else
              :activeTab="activeTab"
              :payouts="filteredPayouts"
              :builders="builders"
              :auditLogs="overview.auditLogs"
              v-model:statusFilter="statusFilter"
              :busyId="busyId"
              :planDrafts="planDrafts"
              :statusDrafts="statusDrafts"
              @refresh="loadAll"
              @disburse="openDisburseModal"
              @reject="rejectPayout"
              @savePlan="saveBuilderPlan"
              @moderateBuilder="moderateBuilder"
            />
          </template>
        </main>
      </div>
    </div>

    <nav
      aria-label="Navigasi Cepat Admin"
      class="fixed inset-x-0 bottom-0 z-30 border-t-2 border-slate-950 bg-surface lg:hidden"
    >
      <div class="mx-auto grid h-14 max-w-lg grid-cols-3 items-center">
        <button
          v-for="item in [
            { id: 'payouts', label: t('admin.tabPayouts'), icon: 'landmark' },
            { id: 'builders', label: t('admin.tabBuilders'), icon: 'users' },
            { id: 'audit', label: t('admin.tabAudit'), icon: 'terminal' },
          ] as const"
          :key="item.id"
          type="button"
          @click="activeTab = item.id"
          :class="activeTab === item.id ? 'font-semibold text-amber-700' : 'text-slate-600'"
          class="flex min-h-[44px] flex-col items-center justify-center gap-0.5 text-[11px]"
        >
          <AppIcon :name="item.icon" :size="17" />
          <span class="truncate">{{ item.label.split(" ")[0] }}</span>
        </button>
      </div>
    </nav>

    <AdminDisburseSheet
      :payout="disburseTarget"
      :sandboxMode="overview.sandboxMode"
      :busy="Boolean(disburseTarget && busyId === disburseTarget.id)"
      @close="disburseTarget = null"
      @submit="disbursePayout"
    />

    <AppToast v-if="toast" :message="toast.message" :variant="toast.variant" />
  </div>
</template>
