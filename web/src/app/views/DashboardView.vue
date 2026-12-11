<script setup lang="ts">
import { computed, ref } from "vue";
import DashboardHeader from "../components/dashboard/shell/DashboardHeader.vue";
import DashboardMobileNav from "../components/dashboard/shell/DashboardMobileNav.vue";
import DashboardSidebar from "../components/dashboard/shell/DashboardSidebar.vue";
import DashboardStatusBanners from "../components/dashboard/shell/DashboardStatusBanners.vue";
import DashboardWorkspaceFooter from "../components/dashboard/shell/DashboardWorkspaceFooter.vue";
import AppToast from "../components/common/AppToast.vue";
import GlobalOrdersPayoutPanel from "../components/dashboard/GlobalOrdersPayoutPanel.vue";
import GlobalProductsPanel from "../components/dashboard/GlobalProductsPanel.vue";
import CommandPaletteSheet from "../components/dashboard/shell/CommandPaletteSheet.vue";
import NewProductSheet from "../components/dashboard/shell/NewProductSheet.vue";
import ProductWorkspaceBody from "../components/dashboard/shell/ProductWorkspaceBody.vue";
import WorkspaceStatusBar from "../components/dashboard/shell/WorkspaceStatusBar.vue";
import { useDashboardState } from "../composables/useDashboardState";
import { useI18n } from "../composables/useI18n";
import { CUSTOMERS_SUB_TABS, WS_NAV_ITEMS } from "../lib/dashboardNav";
import { runSandboxSimulation } from "../lib/dashboardSimulation";

const state = useDashboardState();
const { t } = useI18n();

const showIssueModal = ref(false);
const showAddCustomerModal = ref(false);
const simulatingPurchase = ref(false);

async function simulateFromHeader() {
  const aid = state.selectedProduct.value?.id;
  if (!aid) return;
  simulatingPurchase.value = true;
  await runSandboxSimulation(
    aid,
    state.selectedProduct.value?.mode,
    state.switchProductEnvMode,
    state.loadOverview,
    state.showToast
  );
  simulatingPurchase.value = false;
}
const headerTitle = computed(() => {
  if (state.context.value === "product" && state.selectedProduct.value) {
    if (state.activeWsTab.value === "customers") {
      const sub = CUSTOMERS_SUB_TABS.find((tab) => tab.id === state.customersSubTab.value);
      const subLabel = sub?.labelKey ? t(sub.labelKey) : sub?.label || t("nav.wsCustomers");
      return `${state.selectedProduct.value.name} · ${subLabel}`;
    }
    const item = WS_NAV_ITEMS.find((tab) => tab.id === state.activeWsTab.value);
    const tabLabel = item?.labelKey ? t(item.labelKey) : item?.label || "Workspace";
    return `${state.selectedProduct.value.name} · ${tabLabel}`;
  }
  const map: Record<string, string> = {
    products: t("nav.products"),
    customers: t("nav.customers"),
    payout: t("nav.payout"),
    gateways: t("nav.gateways"),
    account: t("nav.account"),
  };
  return map[state.activeGlobalTab.value] || t("nav.products");
});
</script>

<template>
  <div class="flex min-h-screen flex-col bg-canvas-app text-slate-950 antialiased">
    <div
      v-if="state.mobileSidebarOpen.value"
      @click="state.mobileSidebarOpen.value = false"
      class="fixed inset-0 z-30 bg-slate-950/30 lg:hidden"
    ></div>

    <div class="relative flex min-h-0 flex-1">
      <DashboardSidebar
        :context="state.context.value"
        :activeGlobalTab="state.activeGlobalTab.value"
        :activeWsTab="state.activeWsTab.value"
        :activeMonetizationSubTab="state.monetizationSubTab.value"
        :activeCustomersSubTab="state.customersSubTab.value"
        :activeDistSubTab="state.distSubTab.value"
        :productMode="state.selectedProduct.value?.productMode || 'hybrid'"
        :productEnvMode="state.selectedProduct.value?.mode === 'test' ? 'test' : 'live'"
        :switchingMode="state.switchingProductMode.value"
        :globalNavItems="state.globalNavItems.value"
        :wsNavItems="WS_NAV_ITEMS"
        :customersSubTabs="CUSTOMERS_SUB_TABS"
        :selectedProductName="state.selectedProduct.value?.name"
        :mobileOpen="state.mobileSidebarOpen.value"
        :collapsed="state.sidebarCollapsed.value"
        :planLabel="state.currentPlanLabel.value"
        :activations="state.currentActivations.value"
        :maxActivations="state.currentMaxActivations.value"
        @toggleCollapse="state.toggleSidebar"
        @switchGlobal="state.switchGlobal"
        @switchWs="state.switchWs"
        @selectCustomerSub="state.switchCustomerSub"
        @switchCoupons="state.switchCoupons"
        @switchTransactions="state.switchTransactions"
        @switchWebhooks="state.switchWebhooks"
        @switchReleases="state.switchReleases"
        @switchProductMode="state.switchProductEnvMode"
        @newProduct="state.showNewProductModal.value = true"
        @signOut="state.signOut"
      />

      <div class="flex min-w-0 flex-1 flex-col">
        <DashboardHeader
          :title="headerTitle"
          :context="state.context.value"
          :showNewProductAction="state.context.value === 'global'"
          :showIssueLicenseAction="
            state.context.value === 'product' &&
            state.activeWsTab.value === 'licensing' &&
            state.licenseSubTab.value === 'keys'
          "
          :showAddCustomerAction="
            state.context.value === 'product' &&
            state.activeWsTab.value === 'customers' &&
            state.customersSubTab.value === 'customers'
          "
          :showSimulateAction="
            state.context.value === 'product' &&
            state.activeWsTab.value === 'licensing' &&
            state.licenseSubTab.value === 'keys'
          "
          :simulating="simulatingPurchase"
          :productEnvMode="state.selectedProduct.value?.mode === 'test' ? 'test' : 'live'"
          @toggleMobileSidebar="state.mobileSidebarOpen.value = !state.mobileSidebarOpen.value"
          @openCmd="
            state.showCmdModal.value = true;
            state.cmdQuery.value = '';
          "
          @newProduct="state.showNewProductModal.value = true"
          @issueLicense="showIssueModal = true"
          @addCustomer="showAddCustomerModal = true"
          @simulate="simulateFromHeader"
          @backProducts="state.switchGlobal('products')"
        />

        <main
          class="min-w-0 flex-1 divide-y-2 divide-slate-950 pb-[calc(4.5rem+env(safe-area-inset-bottom))] lg:pb-6"
        >
          <WorkspaceStatusBar
            :engineHealth="state.engineHealth.value"
            :userEmail="state.session.value.data?.user?.email || ''"
            :productEnvMode="
              state.context.value === 'product'
                ? state.selectedProduct.value?.mode === 'test'
                  ? 'test'
                  : 'live'
                : null
            "
          />
          <DashboardStatusBanners
            :isTestProduct="
              state.context.value === 'product' && state.selectedProduct.value?.mode === 'test'
            "
            :createdApiKeyReveal="state.createdApiKeyReveal.value"
            :loadError="state.loadError.value"
            @copyApiKey="state.copyNewApiKey"
            @dismissApiKey="state.createdApiKeyReveal.value = null"
          />

          <template v-if="state.context.value === 'global'">
            <GlobalProductsPanel
              v-if="state.activeGlobalTab.value === 'products'"
              :products="state.products.value"
              :licenses="state.licenses.value"
              :connectors="state.connectors.value"
              :loading="state.loading.value"
              :engineHealth="state.engineHealth.value"
              :payoutSummary="state.payoutSummary.value"
              :userEmail="state.session.value.data?.user?.email || ''"
              @openProduct="state.openWorkspace"
              @newProduct="state.showNewProductModal.value = true"
              @goOrders="state.switchGlobal('customers')"
              @goPayout="state.switchGlobal('payout')"
            />
            <GlobalOrdersPayoutPanel
              v-else
              :tab="state.activeGlobalTab.value"
              :products="state.products.value"
              :licenses="state.licenses.value"
              :connectors="state.connectors.value"
              :ledgerEntries="state.ledgerEntries.value"
              :payoutSummary="state.payoutSummary.value"
              :accountPlan="state.accountPlan.value"
              :userEmail="state.session.value.data?.user?.email"
              :emailVerified="Boolean(state.session.value.data?.user?.emailVerified)"
              @toast="state.showToast"
              @planUpdated="state.loadOverview"
              @openProduct="(aid) => state.openWorkspace(aid, 'licensing')"
            />
          </template>

          <ProductWorkspaceBody
            v-else-if="state.selectedProduct.value"
            :product="state.selectedProduct.value"
            :activeWsTab="state.activeWsTab.value"
            :monetizationSubTab="state.monetizationSubTab.value"
            :customersSubTab="state.customersSubTab.value"
            :licenseSubTab="state.licenseSubTab.value"
            :distSubTab="state.distSubTab.value"
            :settingsSubTab="state.settingsSubTab.value"
            :productLicenses="state.productLicenses.value"
            :activeConnectorsCount="state.activeConnectorsCount.value"
            :publicKey="state.publicKey.value"
            :revealedApiKey="
              state.createdApiKeyReveal.value?.appId === state.selectedProduct.value.id
                ? (state.createdApiKeyReveal.value?.apiKey ?? '')
                : ''
            "
            :sandboxMode="
              Boolean(state.accountPlan.value?.sandboxMode || state.engineHealth.value?.sandboxMode)
            "
            :connectors="state.connectors.value"
            :upstreams="state.upstreams.value"
            :resellers="state.resellers.value"
            :domains="state.domains.value"
            :auditLogs="state.auditLogs.value"
            :meteringMetrics="state.meteringMetrics.value"
            :issueModalOpen="showIssueModal"
            @closeIssueModal="showIssueModal = false"
            :addCustomerModalOpen="showAddCustomerModal"
            @closeAddCustomerModal="showAddCustomerModal = false"
            @update:monetizationSubTab="(v) => (state.monetizationSubTab.value = v)"
            @update:customersSubTab="(v) => (state.customersSubTab.value = v)"
            @update:licenseSubTab="(v) => (state.licenseSubTab.value = v)"
            @update:distSubTab="(v) => (state.distSubTab.value = v)"
            @update:settingsSubTab="(v) => (state.settingsSubTab.value = v)"
            @copyKey="state.copyEd25519Key"
            @goLicenses="state.switchWs('licensing')"
            @simulated="
              (m) => {
                state.showToast(m, 'success');
                state.loadOverview();
              }
            "
            @toast="state.showToast"
            @refresh="state.loadOverview"
            @backProducts="state.switchGlobal('products')"
            @keyRotated="(k) => (state.publicKey.value = k)"
            @apiKeyRotated="
              (payload) => {
                const p = state.selectedProduct.value;
                if (!p) return;
                if (payload.mode === 'test') {
                  (p as any).testApiKeyPreview = payload.apiKeyPreview;
                  return;
                }
                p.apiKeyPreview = payload.apiKeyPreview;
                state.createdApiKeyReveal.value = {
                  appId: p.id,
                  name: p.name,
                  apiKey: payload.apiKey,
                };
              }
            "
          />
        </main>

        <DashboardWorkspaceFooter v-if="state.context.value === 'product'" />
      </div>
    </div>

    <DashboardMobileNav
      :items="state.globalNavItems.value"
      :activeTab="state.activeGlobalTab.value"
      :context="state.context.value"
      @select="state.switchGlobal"
    />

    <CommandPaletteSheet
      :open="state.showCmdModal.value"
      :query="state.cmdQuery.value"
      :activeIdx="state.cmdActiveIdx.value"
      :items="state.cmdItems.value"
      @update:query="(v) => (state.cmdQuery.value = v)"
      @close="state.showCmdModal.value = false"
      @select="
        (fn) => {
          state.showCmdModal.value = false;
          fn();
        }
      "
    />

    <NewProductSheet
      :open="state.showNewProductModal.value"
      :creating="state.creatingProd.value"
      @close="state.showNewProductModal.value = false"
      @submit="state.createProduct"
    />

    <AppToast />
  </div>
</template>
