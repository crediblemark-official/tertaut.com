import { watch, type Ref } from "vue";
import type { RouteLocationNormalizedLoaded, Router } from "vue-router";
import type {
  CustomersSubTab,
  DistSubTab,
  GlobalTab,
  MonetizationSubTab,
  WsTab,
} from "../lib/dashboardNav";

export function useDashboardRouting(
  route: RouteLocationNormalizedLoaded,
  router: Router,
  state: {
    context: Ref<"global" | "product">;
    activeGlobalTab: Ref<GlobalTab>;
    selectedProductId: Ref<string | null>;
    activeWsTab: Ref<WsTab>;
    monetizationSubTab: Ref<MonetizationSubTab>;
    customersSubTab: Ref<CustomersSubTab>;
    distSubTab: Ref<DistSubTab>;
    mobileSidebarOpen: Ref<boolean>;
    sidebarCollapsed: Ref<boolean>;
  },
  fetchProductContextData: (pid: string) => Promise<void>
) {
  function toggleSidebar() {
    state.sidebarCollapsed.value = !state.sidebarCollapsed.value;
    try {
      localStorage.setItem("tertaut_sidebar_collapsed", state.sidebarCollapsed.value ? "1" : "0");
    } catch {
      // ignore
    }
  }

  function syncStateFromRoute() {
    const path = route.path;
    const appId = typeof route.params.appId === "string" ? route.params.appId : null;
    const tabParam = typeof route.params.tab === "string" ? route.params.tab : "overview";
    if (appId) {
      state.context.value = "product";
      const changed = state.selectedProductId.value !== appId;
      state.selectedProductId.value = appId;
      const customerSubs: CustomersSubTab[] = [
        "customers",
        "entitlements",
        "metering",
        "resellers",
      ];
      if (customerSubs.includes(tabParam as CustomersSubTab)) {
        state.activeWsTab.value = "customers";
        state.customersSubTab.value = tabParam as CustomersSubTab;
      } else if (tabParam === "coupons" || tabParam === "transactions") {
        state.activeWsTab.value = "monetization";
        state.monetizationSubTab.value = tabParam;
      } else if (tabParam === "webhooks" || tabParam === "releases") {
        state.activeWsTab.value = "distribution";
        state.distSubTab.value = tabParam === "webhooks" ? "outbound" : "releases";
      } else {
        const legacyMap: Record<string, WsTab> = {
          pricing: "monetization",
          licenses: "licensing",
          integrations: "distribution",
          enterprise: "distribution",
        };
        const mapped = legacyMap[tabParam] || tabParam;
        const valid: WsTab[] = [
          "overview",
          "monetization",
          "customers",
          "licensing",
          "distribution",
          "settings",
        ];
        state.activeWsTab.value = valid.includes(mapped as WsTab) ? (mapped as WsTab) : "overview";
      }
      if (changed) void fetchProductContextData(appId);
      return;
    }
    state.context.value = "global";
    if (path.endsWith("/customers") || path.endsWith("/orders"))
      state.activeGlobalTab.value = "customers";
    else if (path.endsWith("/payouts")) state.activeGlobalTab.value = "payout";
    else if (path.endsWith("/gateways")) state.activeGlobalTab.value = "gateways";
    else if (path.endsWith("/billing")) state.activeGlobalTab.value = "account";
    else state.activeGlobalTab.value = "products";
  }

  watch(() => route.fullPath, syncStateFromRoute, { immediate: true });

  const switchGlobal = (tab: GlobalTab) => {
    state.mobileSidebarOpen.value = false;
    const map: Record<GlobalTab, string> = {
      products: "/dashboard/products",
      customers: "/dashboard/customers",
      payout: "/dashboard/payouts",
      gateways: "/dashboard/gateways",
      account: "/dashboard/billing",
    };
    router.push(map[tab]);
  };

  const openWorkspace = async (pid: string, tab: WsTab = "licensing") => {
    state.mobileSidebarOpen.value = false;
    await router.push(`/dashboard/p/${encodeURIComponent(pid)}/${tab}`);
  };

  const pushProductTab = (seg: string) => {
    state.mobileSidebarOpen.value = false;
    if (state.selectedProductId.value) {
      router.push(`/dashboard/p/${encodeURIComponent(state.selectedProductId.value)}/${seg}`);
    }
  };

  return {
    toggleSidebar,
    switchGlobal,
    openWorkspace,
    switchWs: (tab: WsTab) => {
      if (tab === "monetization") state.monetizationSubTab.value = "plans";
      pushProductTab(tab);
    },
    switchCustomerSub: (sub: CustomersSubTab) => {
      state.customersSubTab.value = sub;
      pushProductTab(sub);
    },
    switchCoupons: () => {
      state.activeWsTab.value = "monetization";
      state.monetizationSubTab.value = "coupons";
      pushProductTab("coupons");
    },
    switchTransactions: () => {
      state.activeWsTab.value = "monetization";
      state.monetizationSubTab.value = "transactions";
      pushProductTab("transactions");
    },
    switchWebhooks: () => {
      state.activeWsTab.value = "distribution";
      state.distSubTab.value = "outbound";
      pushProductTab("webhooks");
    },
    switchReleases: () => {
      state.distSubTab.value = "releases";
      pushProductTab("releases");
    },
  };
}
