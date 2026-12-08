<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import AppIcon from "../components/AppIcon.vue";
import AdminSidebar, { type AdminTab } from "../components/admin/AdminSidebar.vue";
import AdminTables from "../components/admin/AdminTables.vue";
import AppToast from "../components/common/AppToast.vue";
import DashboardHeader from "../components/dashboard/shell/DashboardHeader.vue";
import WorkspaceStatusBar from "../components/dashboard/shell/WorkspaceStatusBar.vue";
import { useI18n } from "../composables/useI18n";
import { apiJson, formatCurrency } from "../lib/api";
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
const toast = ref<{ message: string; variant: "success" | "error" } | null>(null);

const overview = ref({
  buildersCount: 0,
  productsCount: 0,
  activeLicensesCount: 0,
  pendingPayoutsCount: 0,
  pendingPayoutsCents: 0,
  sandboxMode: false,
  auditLogs: [] as any[],
});
const payouts = ref<any[]>([]);
const builders = ref<any[]>([]);
const planDrafts = ref<Record<string, string>>({});

const headerTitle = computed(() => {
  const map: Record<AdminTab, string> = {
    payouts: t("admin.tabPayouts"),
    builders: t("admin.tabBuilders"),
    audit: t("admin.tabAudit"),
  };
  return `${t("status.adminBadge")} · ${map[activeTab.value]}`;
});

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
    const [ov, py, bd] = await Promise.all([
      apiJson<typeof overview.value>("/v1/admin/overview"),
      apiJson<{ payouts: any[] }>("/v1/admin/payouts"),
      apiJson<{ builders: any[] }>("/v1/admin/builders"),
    ]);
    overview.value = ov;
    payouts.value = py.payouts || [];
    builders.value = bd.builders || [];
    for (const b of builders.value) planDrafts.value[b.id] = b.planTier || "free";
  } catch (err: any) {
    if (err?.status === 403) forbidden.value = true;
    else showToast(err?.message || t("common.errorGeneric"), "error");
  } finally {
    loading.value = false;
  }
}

async function disbursePayout(id: string) {
  busyId.value = id;
  try {
    await apiJson(`/v1/admin/payouts/${id}/disburse`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({}),
    });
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
            <div class="grid grid-cols-2 gap-3.5 bg-slate-100/80 p-4 lg:grid-cols-4 lg:p-6">
              <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
                <div class="flex items-center justify-between">
                  <span
                    class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700"
                    >{{ t("admin.kpiBuilders") }}</span
                  >
                  <span
                    class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-slate-100"
                    ><AppIcon name="users" :size="13"
                  /></span>
                </div>
                <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums">
                  {{ overview.buildersCount }}
                </div>
              </div>
              <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
                <div class="flex items-center justify-between">
                  <span
                    class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700"
                    >{{ t("admin.kpiProducts") }}</span
                  >
                  <span
                    class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-slate-100"
                    ><AppIcon name="layers" :size="13"
                  /></span>
                </div>
                <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums">
                  {{ overview.productsCount }}
                </div>
              </div>
              <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
                <div class="flex items-center justify-between">
                  <span
                    class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700"
                    >{{ t("admin.kpiActiveLicenses") }}</span
                  >
                  <span
                    class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-emerald-100 text-emerald-800"
                    ><AppIcon name="key" :size="13"
                  /></span>
                </div>
                <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums">
                  {{ overview.activeLicensesCount }}
                </div>
              </div>
              <button
                type="button"
                @click="activeTab = 'payouts'"
                class="flex flex-col justify-between border-2 border-slate-950 bg-amber-300 p-4 text-left wa-cta-offset transition hover:-translate-y-0.5 hover:bg-amber-200"
              >
                <div class="flex w-full items-center justify-between">
                  <span
                    class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950"
                    >{{ t("admin.kpiPendingPayouts") }}</span
                  >
                  <span
                    class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-surface"
                    ><AppIcon name="landmark" :size="13"
                  /></span>
                </div>
                <div class="mt-3 truncate font-mono text-2xl font-extrabold tabular-nums">
                  {{ overview.pendingPayoutsCount }} ·
                  {{ formatCurrency(overview.pendingPayoutsCents, "IDR") }}
                </div>
              </button>
            </div>

            <AdminTables
              :activeTab="activeTab"
              :payouts="filteredPayouts"
              :builders="builders"
              :auditLogs="overview.auditLogs"
              v-model:statusFilter="statusFilter"
              :busyId="busyId"
              :planDrafts="planDrafts"
              @refresh="loadAll"
              @disburse="disbursePayout"
              @reject="rejectPayout"
              @savePlan="saveBuilderPlan"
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

    <AppToast v-if="toast" :message="toast.message" :variant="toast.variant" />
  </div>
</template>
