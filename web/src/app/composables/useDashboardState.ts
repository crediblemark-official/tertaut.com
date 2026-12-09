import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { authClient } from "../lib/auth";
import {
  PLAN_LABEL_MAP,
  type CustomersSubTab,
  type DistSubTab,
  type GlobalTab,
  type LicenseSubTab,
  type MonetizationSubTab,
  type NavItem,
  type SettingsSubTab,
  type WsTab,
} from "../lib/dashboardNav";
import { useDashboardActions } from "./useDashboardActions";
import { useDashboardRouting } from "./useDashboardRouting";
import { useToast } from "./useToast";

export function useDashboardState() {
  const route = useRoute();
  const router = useRouter();
  const session = authClient.useSession();
  const { show: showToast } = useToast();

  const context = ref<"global" | "product">("global");
  const activeGlobalTab = ref<GlobalTab>("products");
  const selectedProductId = ref<string | null>(null);
  const activeWsTab = ref<WsTab>("licensing");
  const monetizationSubTab = ref<MonetizationSubTab>("plans");
  const customersSubTab = ref<CustomersSubTab>("customers");
  const licenseSubTab = ref<LicenseSubTab>("keys");
  const distSubTab = ref<DistSubTab>("proxy");
  const settingsSubTab = ref<SettingsSubTab>("general");
  const mobileSidebarOpen = ref(false);
  const sidebarCollapsed = ref(false);
  const showAdvancedMode = ref(
    typeof window !== "undefined" && window.localStorage.getItem("tertaut_advanced_mode") === "1"
  );
  function toggleAdvancedMode() {
    showAdvancedMode.value = !showAdvancedMode.value;
    if (typeof window !== "undefined") {
      window.localStorage.setItem("tertaut_advanced_mode", showAdvancedMode.value ? "1" : "0");
    }
  }

  const loading = ref(true);
  const loadError = ref("");
  const publicKey = ref("");
  const engineHealth = ref<{ ok: boolean; version?: string; sandboxMode?: boolean } | null>(null);
  const products = ref<any[]>([]);
  const licenses = ref<any[]>([]);
  const upstreams = ref<any[]>([]);
  const connectors = ref<any[]>([]);
  const resellers = ref<any[]>([]);
  const domains = ref<any[]>([]);
  const auditLogs = ref<any[]>([]);
  const meteringMetrics = ref<any[]>([]);
  const accountPlan = ref<any>({
    planTier: "free",
    sandboxMode: false,
    usage: { activeActivations: 0, maxActiveActivations: 250, productsCount: 0, maxProducts: 1 },
  });
  const ledgerEntries = ref<any[]>([]);
  const payoutSummary = ref<any>({ availableCents: 0, pendingSettlementCents: 0, payouts: [] });
  const showNewProductModal = ref(false);
  const creatingProd = ref(false);
  const createdApiKeyReveal = ref<{ appId: string; name: string; apiKey: string } | null>(null);
  const showCmdModal = ref(false);
  const cmdQuery = ref("");
  const cmdActiveIdx = ref(0);

  const globalNavItems = computed<NavItem<GlobalTab>[]>(() => [
    { id: "products", label: "Produk", labelKey: "nav.products", icon: "layers" },
    {
      id: "customers",
      label: "Pelanggan & Pesanan",
      labelKey: "nav.customers",
      icon: "users",
      badge: licenses.value.length,
    },
    { id: "payout", label: "Penarikan & Pajak", labelKey: "nav.payout", icon: "landmark" },
    { id: "gateways", label: "Gerbang Pembayaran", labelKey: "nav.gateways", icon: "plug" },
    { id: "account", label: "Akun & Tagihan", labelKey: "nav.account", icon: "sliders" },
  ]);

  const currentPlanLabel = computed(
    () => PLAN_LABEL_MAP[String(accountPlan.value?.planTier || "free")] || "Free ($0)"
  );
  const currentActivations = computed(() =>
    Number(accountPlan.value?.usage?.activeActivations ?? 0)
  );
  const currentMaxActivations = computed(
    () => accountPlan.value?.usage?.maxActiveActivations ?? null
  );
  const selectedProduct = computed(
    () => products.value.find((p) => p.id === selectedProductId.value) || null
  );
  const productLicenses = computed(() => {
    const envMode = selectedProduct.value?.mode === "test" ? "test" : "live";
    return licenses.value.filter(
      (l) => l.appId === selectedProductId.value && (l.mode || "live") === envMode
    );
  });
  const activeConnectorsCount = computed(() => connectors.value.filter((c) => c.enabled).length);

  let fetchContextFn: (pid: string) => Promise<void> = async () => {};
  const routing = useDashboardRouting(
    route,
    router,
    {
      context,
      activeGlobalTab,
      selectedProductId,
      activeWsTab,
      monetizationSubTab,
      customersSubTab,
      distSubTab,
      mobileSidebarOpen,
      sidebarCollapsed,
    },
    (pid) => fetchContextFn(pid)
  );
  const actions = useDashboardActions(
    route,
    {
      context,
      selectedProductId,
      selectedProduct,
      settingsSubTab,
      loading,
      loadError,
      publicKey,
      engineHealth,
      products,
      licenses,
      upstreams,
      connectors,
      resellers,
      domains,
      auditLogs,
      meteringMetrics,
      accountPlan,
      ledgerEntries,
      payoutSummary,
      showNewProductModal,
      creatingProd,
      createdApiKeyReveal,
    },
    showToast,
    routing.openWorkspace
  );
  fetchContextFn = actions.fetchProductContextData;

  const cmdItems = computed(() => {
    const q = cmdQuery.value.toLowerCase();
    const base = [
      ...products.value.map((p) => ({
        label: `Workspace: ${p.name}`,
        sub: p.id,
        action: () => routing.openWorkspace(p.id),
      })),
      {
        label: "Menu: Produk",
        sub: "Daftar semua produk",
        action: () => routing.switchGlobal("products"),
      },
      {
        label: "Menu: Customers & Pesanan",
        sub: "Transaksi & lisensi",
        action: () => routing.switchGlobal("customers"),
      },
      {
        label: "Menu: Payout & Tax",
        sub: "Saldo MoR & settlement",
        action: () => routing.switchGlobal("payout"),
      },
      {
        label: "Menu: Payment Gateways",
        sub: "Konektor gateway global",
        action: () => routing.switchGlobal("gateways"),
      },
      {
        label: "Menu: Akun & Billing",
        sub: "Paket & sesi",
        action: () => routing.switchGlobal("account"),
      },
    ];
    return base.filter((x) => x.label.toLowerCase().includes(q) || x.sub.toLowerCase().includes(q));
  });

  watch(cmdItems, () => {
    cmdActiveIdx.value = 0;
  });

  function handleKeydown(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      showCmdModal.value = !showCmdModal.value;
      cmdQuery.value = "";
      cmdActiveIdx.value = 0;
      return;
    }
    if (e.key === "Escape") {
      showCmdModal.value = false;
      showNewProductModal.value = false;
      mobileSidebarOpen.value = false;
      return;
    }
    if (showCmdModal.value && cmdItems.value.length > 0) {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        cmdActiveIdx.value = (cmdActiveIdx.value + 1) % cmdItems.value.length;
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        cmdActiveIdx.value =
          (cmdActiveIdx.value - 1 + cmdItems.value.length) % cmdItems.value.length;
      } else if (e.key === "Enter" && cmdItems.value[cmdActiveIdx.value]) {
        e.preventDefault();
        const target = cmdItems.value[cmdActiveIdx.value];
        showCmdModal.value = false;
        target.action();
      }
    }
  }

  onMounted(() => {
    try {
      sidebarCollapsed.value = localStorage.getItem("tertaut_sidebar_collapsed") === "1";
    } catch {}
    actions.loadOverview();
    window.addEventListener("keydown", handleKeydown);
  });
  onBeforeUnmount(() => window.removeEventListener("keydown", handleKeydown));

  return {
    session,
    context,
    activeGlobalTab,
    selectedProductId,
    activeWsTab,
    monetizationSubTab,
    customersSubTab,
    licenseSubTab,
    distSubTab,
    settingsSubTab,
    mobileSidebarOpen,
    sidebarCollapsed,
    globalNavItems,
    loading,
    loadError,
    publicKey,
    engineHealth,
    products,
    licenses,
    upstreams,
    connectors,
    resellers,
    domains,
    auditLogs,
    meteringMetrics,
    accountPlan,
    ledgerEntries,
    payoutSummary,
    currentPlanLabel,
    currentActivations,
    currentMaxActivations,
    selectedProduct,
    productLicenses,
    activeConnectorsCount,
    showNewProductModal,
    creatingProd,
    createdApiKeyReveal,
    showCmdModal,
    cmdQuery,
    cmdActiveIdx,
    cmdItems,
    showAdvancedMode,
    toggleAdvancedMode,
    showToast,
    ...routing,
    ...actions,
  };
}
