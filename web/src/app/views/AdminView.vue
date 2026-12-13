<script setup lang="ts">
import AppIcon from "../components/AppIcon.vue";
import AdminCouponsTab from "../components/admin/AdminCouponsTab.vue";
import AdminDisburseSheet from "../components/admin/AdminDisburseSheet.vue";
import AdminKpiRail from "../components/admin/AdminKpiRail.vue";
import AdminManagedPaymentsTab from "../components/admin/AdminManagedPaymentsTab.vue";
import AdminProductsTab from "../components/admin/AdminProductsTab.vue";
import AdminSettingsTab from "../components/admin/AdminSettingsTab.vue";
import AdminSidebar from "../components/admin/AdminSidebar.vue";
import AdminTables from "../components/admin/AdminTables.vue";
import AdminTransactionsTab from "../components/admin/AdminTransactionsTab.vue";
import AdminWebhooksTab from "../components/admin/AdminWebhooksTab.vue";
import AppToast from "../components/common/AppToast.vue";
import DashboardHeader from "../components/dashboard/shell/DashboardHeader.vue";
import WorkspaceStatusBar from "../components/dashboard/shell/WorkspaceStatusBar.vue";
import { useAdminPanel } from "../composables/useAdminPanel";

const a = useAdminPanel();
const { t } = a;
</script>

<template>
  <div class="flex min-h-screen flex-col bg-canvas-app text-slate-950 antialiased">
    <div
      v-if="a.mobileSidebarOpen.value"
      @click="a.mobileSidebarOpen.value = false"
      class="fixed inset-0 z-30 bg-slate-950/30 lg:hidden"
    ></div>

    <div class="relative flex min-h-0 flex-1">
      <AdminSidebar
        :activeTab="a.activeTab.value"
        :mobileOpen="a.mobileSidebarOpen.value"
        :collapsed="a.sidebarCollapsed.value"
        :sandboxMode="a.overview.value.sandboxMode"
        :pendingCount="a.overview.value.pendingPayoutsCount"
        @toggleCollapse="a.sidebarCollapsed.value = !a.sidebarCollapsed.value"
        @selectTab="
          (tab) => {
            a.activeTab.value = tab;
            a.mobileSidebarOpen.value = false;
          }
        "
        @signOut="a.signOut"
      />

      <div class="flex min-w-0 flex-1 flex-col">
        <DashboardHeader
          :title="a.headerTitle.value"
          context="global"
          :showNewProductAction="false"
          @toggleMobileSidebar="a.mobileSidebarOpen.value = !a.mobileSidebarOpen.value"
          @openCmd="a.loadAll"
        />

        <main
          class="min-w-0 flex-1 divide-y-2 divide-slate-950 pb-[calc(4.5rem+env(safe-area-inset-bottom))] lg:pb-6"
        >
          <WorkspaceStatusBar
            :engineHealth="{
              ok: !a.loading.value,
              version: '3',
              sandboxMode: a.overview.value.sandboxMode,
            }"
            :userEmail="a.userEmail.value || 'admin'"
          />

          <div v-if="a.loading.value" class="p-8 text-center font-mono text-xs font-bold">
            {{ t("common.loading") }}
          </div>

          <div v-else-if="a.forbidden.value" class="p-6">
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
              :buildersCount="a.overview.value.buildersCount"
              :productsCount="a.overview.value.productsCount"
              :activeLicensesCount="a.overview.value.activeLicensesCount"
              :pendingPayoutsCount="a.overview.value.pendingPayoutsCount"
              :pendingPayoutsCents="a.overview.value.pendingPayoutsCents"
              :totalGrossCents="a.overview.value.totalGrossCents"
              :totalPlatformFeeCents="a.overview.value.totalPlatformFeeCents"
              @openPayouts="a.activeTab.value = 'payouts'"
              @openTransactions="a.activeTab.value = 'transactions'"
            />

            <AdminManagedPaymentsTab
              v-if="a.activeTab.value === 'managed_payments'"
              @toast="
                (msg, variant) => (a.toast.value = { message: msg, variant: variant || 'success' })
              "
            />
            <AdminTransactionsTab
              v-else-if="a.activeTab.value === 'transactions'"
              :transactions="a.filteredTransactions.value"
              :busyId="a.busyId.value"
              v-model:search="a.txSearch.value"
              v-model:trackFilter="a.txTrack.value"
              v-model:daysFilter="a.txDays.value"
              @refresh="a.loadAll"
              @refund="a.refundTransaction"
            />
            <AdminProductsTab
              v-else-if="a.activeTab.value === 'products'"
              :products="a.adminProducts.value"
              :busyId="a.busyId.value"
              @refresh="a.loadAll"
              @moderate="a.moderateProduct"
            />
            <AdminWebhooksTab
              v-else-if="a.activeTab.value === 'webhooks'"
              :deliveries="a.filteredWebhooks.value"
              v-model:statusFilter="a.webhookStatus.value"
              :busyId="a.busyId.value"
              @refresh="a.loadAll"
              @retry="a.retryWebhook"
            />
            <AdminCouponsTab
              v-else-if="a.activeTab.value === 'coupons'"
              :coupons="a.platformCoupons.value"
              :busyId="a.busyId.value"
              @create="a.createPlatformCoupon"
              @remove="a.deletePlatformCoupon"
            />
            <AdminSettingsTab
              v-else-if="a.activeTab.value === 'settings'"
              :settings="a.platformSettings.value"
              :saving="a.savingSettings.value"
              @save="a.savePlatformSettings"
            />
            <AdminTables
              v-else
              :activeTab="a.activeTab.value"
              :payouts="a.filteredPayouts.value"
              :builders="a.builders.value"
              :auditLogs="a.overview.value.auditLogs"
              v-model:statusFilter="a.statusFilter.value"
              :busyId="a.busyId.value"
              :planDrafts="a.planDrafts.value"
              :statusDrafts="a.statusDrafts.value"
              @refresh="a.loadAll"
              @disburse="a.openDisburseModal"
              @reject="a.rejectPayout"
              @savePlan="a.saveBuilderPlan"
              @moderateBuilder="a.moderateBuilder"
            />
          </template>
        </main>
      </div>
    </div>

    <nav
      aria-label="Navigasi Cepat Admin"
      class="fixed inset-x-0 bottom-0 z-30 border-t-2 border-slate-950 bg-surface pb-[env(safe-area-inset-bottom)] lg:hidden"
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
          @click="a.activeTab.value = item.id"
          :class="a.activeTab.value === item.id ? 'font-semibold text-amber-700' : 'text-slate-600'"
          class="flex min-h-[44px] flex-col items-center justify-center gap-0.5 text-[11px]"
        >
          <AppIcon :name="item.icon" :size="17" />
          <span class="truncate">{{ item.label.split(" ")[0] }}</span>
        </button>
      </div>
    </nav>

    <AdminDisburseSheet
      :payout="a.disburseTarget.value"
      :sandboxMode="a.overview.value.sandboxMode"
      :busy="Boolean(a.disburseTarget.value && a.busyId.value === a.disburseTarget.value.id)"
      @close="a.disburseTarget.value = null"
      @submit="a.disbursePayout"
    />

    <AppToast
      v-if="a.toast.value"
      :message="a.toast.value.message"
      :variant="a.toast.value.variant"
    />
  </div>
</template>
