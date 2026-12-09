import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { authClient } from "../lib/auth";
import { apiJson, copyText, extractApiError } from "../lib/api";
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

  const cmdItems = computed(() => {
    const q = cmdQuery.value.toLowerCase();
    const base = [
      ...products.value.map((p) => ({
        label: `Workspace: ${p.name}`,
        sub: p.id,
        action: () => openWorkspace(p.id),
      })),
      { label: "Menu: Produk", sub: "Daftar semua produk", action: () => switchGlobal("products") },
      {
        label: "Menu: Customers & Pesanan",
        sub: "Transaksi & lisensi",
        action: () => switchGlobal("customers"),
      },
      {
        label: "Menu: Payout & Tax",
        sub: "Saldo MoR & settlement",
        action: () => switchGlobal("payout"),
      },
      {
        label: "Menu: Payment Gateways",
        sub: "Konektor gateway global",
        action: () => switchGlobal("gateways"),
      },
      { label: "Menu: Akun & Billing", sub: "Paket & sesi", action: () => switchGlobal("account") },
    ];
    return base.filter((x) => x.label.toLowerCase().includes(q) || x.sub.toLowerCase().includes(q));
  });

  watch(cmdItems, () => {
    cmdActiveIdx.value = 0;
  });

  function toggleSidebar() {
    sidebarCollapsed.value = !sidebarCollapsed.value;
    try {
      localStorage.setItem("tertaut_sidebar_collapsed", sidebarCollapsed.value ? "1" : "0");
    } catch {
      // ignore
    }
  }

  function syncStateFromRoute() {
    const path = route.path;
    const appId = typeof route.params.appId === "string" ? route.params.appId : null;
    const tabParam = typeof route.params.tab === "string" ? route.params.tab : "overview";
    if (appId) {
      context.value = "product";
      const changed = selectedProductId.value !== appId;
      selectedProductId.value = appId;
      const customerSubs: CustomersSubTab[] = [
        "customers",
        "entitlements",
        "metering",
        "resellers",
      ];
      if (customerSubs.includes(tabParam as CustomersSubTab)) {
        activeWsTab.value = "customers";
        customersSubTab.value = tabParam as CustomersSubTab;
      } else if (tabParam === "coupons") {
        activeWsTab.value = "monetization";
        monetizationSubTab.value = "coupons";
      } else if (tabParam === "transactions") {
        activeWsTab.value = "monetization";
        monetizationSubTab.value = "transactions";
      } else if (tabParam === "webhooks") {
        activeWsTab.value = "distribution";
        distSubTab.value = "outbound";
      } else if (tabParam === "releases") {
        activeWsTab.value = "distribution";
        distSubTab.value = "releases";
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
        activeWsTab.value = valid.includes(mapped as WsTab) ? (mapped as WsTab) : "overview";
      }
      if (changed) void fetchProductContextData(appId);
      return;
    }
    context.value = "global";
    if (path.endsWith("/customers") || path.endsWith("/orders"))
      activeGlobalTab.value = "customers";
    else if (path.endsWith("/payouts")) activeGlobalTab.value = "payout";
    else if (path.endsWith("/gateways")) activeGlobalTab.value = "gateways";
    else if (path.endsWith("/billing")) activeGlobalTab.value = "account";
    else activeGlobalTab.value = "products";
  }

  watch(() => route.fullPath, syncStateFromRoute, { immediate: true });

  function switchGlobal(tab: GlobalTab) {
    mobileSidebarOpen.value = false;
    const map: Record<GlobalTab, string> = {
      products: "/dashboard/products",
      customers: "/dashboard/customers",
      payout: "/dashboard/payouts",
      gateways: "/dashboard/gateways",
      account: "/dashboard/billing",
    };
    router.push(map[tab]);
  }

  async function openWorkspace(pid: string, tab: WsTab = "licensing") {
    mobileSidebarOpen.value = false;
    await router.push(`/dashboard/p/${encodeURIComponent(pid)}/${tab}`);
  }

  function switchWs(tab: WsTab) {
    mobileSidebarOpen.value = false;
    if (tab === "monetization") monetizationSubTab.value = "plans";
    if (!selectedProductId.value) return;
    router.push(`/dashboard/p/${encodeURIComponent(selectedProductId.value)}/${tab}`);
  }

  function switchCustomerSub(sub: CustomersSubTab) {
    mobileSidebarOpen.value = false;
    customersSubTab.value = sub;
    if (!selectedProductId.value) return;
    router.push(`/dashboard/p/${encodeURIComponent(selectedProductId.value)}/${sub}`);
  }

  function switchCoupons() {
    mobileSidebarOpen.value = false;
    activeWsTab.value = "monetization";
    monetizationSubTab.value = "coupons";
    if (!selectedProductId.value) return;
    router.push(`/dashboard/p/${encodeURIComponent(selectedProductId.value)}/coupons`);
  }

  function switchTransactions() {
    mobileSidebarOpen.value = false;
    activeWsTab.value = "monetization";
    monetizationSubTab.value = "transactions";
    if (!selectedProductId.value) return;
    router.push(`/dashboard/p/${encodeURIComponent(selectedProductId.value)}/transactions`);
  }

  function switchWebhooks() {
    mobileSidebarOpen.value = false;
    activeWsTab.value = "distribution";
    distSubTab.value = "outbound";
    if (!selectedProductId.value) return;
    router.push(`/dashboard/p/${encodeURIComponent(selectedProductId.value)}/webhooks`);
  }

  function switchReleases() {
    mobileSidebarOpen.value = false;
    distSubTab.value = "releases";
    if (!selectedProductId.value) return;
    router.push(`/dashboard/p/${encodeURIComponent(selectedProductId.value)}/releases`);
  }

  const switchingProductMode = ref(false);
  async function switchProductEnvMode(mode: "live" | "test") {
    const prod = selectedProduct.value;
    if (!prod || prod.mode === mode || switchingProductMode.value) return;
    switchingProductMode.value = true;
    try {
      const updated = await apiJson<any>(`/v1/products/${encodeURIComponent(prod.id)}`, {
        method: "PATCH",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ mode }),
      });
      const nextMode = updated.mode === "test" || updated.mode === "live" ? updated.mode : mode;
      products.value = products.value.map((p) => (p.id === prod.id ? { ...p, mode: nextMode } : p));
      if (nextMode !== mode) {
        products.value = products.value.map((p) => (p.id === prod.id ? { ...p, mode } : p));
        showToast("Mode UI diubah (restart tertaut-server untuk simpan ke DB)");
      } else {
        showToast(`Mode produk diubah ke ${nextMode.toUpperCase()}`);
      }
    } catch (e: any) {
      showToast(extractApiError(e?.message, "Gagal mengubah mode produk"), "error");
    } finally {
      switchingProductMode.value = false;
    }
  }

  async function fetchProductContextData(pid: string) {
    publicKey.value = "";
    try {
      const [pkRes, audRes, mtrRes] = await Promise.all([
        fetch(`/v1/products/${encodeURIComponent(pid)}/public-key`),
        fetch(`/v1/audit-logs?appId=${encodeURIComponent(pid)}&limit=50`),
        fetch(`/v1/metering/summary?appId=${encodeURIComponent(pid)}`),
      ]);
      if (pkRes.ok) publicKey.value = (await pkRes.json()).publicKeyB64 || "";
      if (audRes.ok) auditLogs.value = (await audRes.json()).logs || [];
      if (mtrRes.ok) meteringMetrics.value = (await mtrRes.json()).metrics || [];
    } catch {
      // non-fatal
    }
  }

  async function loadOverview() {
    loading.value = true;
    loadError.value = "";
    try {
      const responses = await Promise.all([
        fetch("/v1/products"),
        fetch("/v1/licenses"),
        fetch("/v1/proxy-upstreams"),
        fetch("/v1/billing-connectors"),
        fetch("/v1/reseller/orgs"),
        fetch("/v1/domains"),
        fetch("/v1/audit-logs?limit=25"),
        fetch("/v1/metering/summary"),
        fetch("/v1/account/plan"),
        fetch("/v1/account/ledger"),
        fetch("/v1/account/payouts"),
        fetch("/health"),
      ]);
      if (responses.slice(0, 11).some((r) => r.status === 401)) {
        window.location.href = `/login/?redirect=${encodeURIComponent(route.fullPath)}`;
        return;
      }
      const [pR, lR, uR, cR, rR, dR, aR, mR, plR, leR, pyR, hR] = responses;
      if (pR.ok) products.value = (await pR.json()).products || [];
      if (lR.ok) licenses.value = (await lR.json()).licenses || [];
      if (uR.ok) upstreams.value = (await uR.json()).upstreams || [];
      if (cR.ok) connectors.value = (await cR.json()).connectors || [];
      if (rR.ok) resellers.value = (await rR.json()).resellers || [];
      if (dR.ok) domains.value = (await dR.json()).domains || [];
      if (aR.ok && context.value === "global") auditLogs.value = (await aR.json()).logs || [];
      if (mR.ok && context.value === "global")
        meteringMetrics.value = (await mR.json()).metrics || [];
      if (plR.ok) accountPlan.value = await plR.json();
      if (leR.ok) ledgerEntries.value = (await leR.json()).entries || [];
      if (pyR.ok) payoutSummary.value = await pyR.json();
      if (hR.ok) engineHealth.value = await hR.json();
      if (selectedProductId.value && context.value === "product") {
        await fetchProductContextData(selectedProductId.value);
      }
    } catch (e: any) {
      loadError.value = extractApiError(e?.message, "Gagal memuat data workspace");
    } finally {
      loading.value = false;
    }
  }

  async function createProduct(payload: {
    name: string;
    slug: string;
    appType: string;
    productMode?: string;
    billingTrack?: string;
    startWith?: "empty" | "import";
    priceCents: number;
    currency: string;
    planName?: string;
    pricingModel?: string;
    billingInterval?: string;
    maxSeats?: number;
    licenseType?: string;
  }) {
    creatingProd.value = true;
    try {
      const slug =
        payload.slug.trim() ||
        payload.name
          .trim()
          .toLowerCase()
          .replace(/[^a-z0-9]+/g, "-");
      const data = await apiJson<any>("/v1/products", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          name: payload.name.trim(),
          slug,
          appType: payload.appType,
          productMode: payload.productMode,
          billingTrack: payload.billingTrack,
          priceCents: payload.priceCents,
          currency: payload.currency,
          planName: payload.planName,
          pricingModel: payload.pricingModel,
          billingInterval: payload.billingInterval,
          maxSeats: payload.maxSeats,
          licenseType: payload.licenseType,
        }),
      });
      showNewProductModal.value = false;
      if (data.apiKey) {
        createdApiKeyReveal.value = { appId: data.id, name: data.name, apiKey: data.apiKey };
      }
      await loadOverview();
      showToast(`Produk ${data.name} dibuat`, "success");
      if (payload.startWith === "import") {
        settingsSubTab.value = "import";
        await openWorkspace(data.id, "settings");
      } else {
        await openWorkspace(data.id, "overview");
      }
    } catch (e: any) {
      showToast(extractApiError(e?.message, "Gagal membuat produk"), "error");
    } finally {
      creatingProd.value = false;
    }
  }

  async function copyEd25519Key() {
    if (publicKey.value && (await copyText(publicKey.value))) {
      showToast(`Ed25519 Key (${selectedProductId.value}) disalin`, "success");
    }
  }

  async function copyNewApiKey() {
    if (createdApiKeyReveal.value && (await copyText(createdApiKeyReveal.value.apiKey))) {
      showToast("S2S API Key produk disalin", "success");
    }
  }

  async function signOut() {
    await authClient.signOut();
    window.location.href = "/login/";
  }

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
    if (showCmdModal.value) {
      if (e.key === "ArrowDown" && cmdItems.value.length > 0) {
        e.preventDefault();
        cmdActiveIdx.value = (cmdActiveIdx.value + 1) % cmdItems.value.length;
      } else if (e.key === "ArrowUp" && cmdItems.value.length > 0) {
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
    } catch {
      // ignore
    }
    loadOverview();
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
    toggleSidebar,
    switchGlobal,
    openWorkspace,
    switchWs,
    switchCustomerSub,
    switchCoupons,
    switchTransactions,
    switchWebhooks,
    switchReleases,
    switchingProductMode,
    switchProductEnvMode,
    showAdvancedMode,
    toggleAdvancedMode,
    loadOverview,
    createProduct,
    copyEd25519Key,
    copyNewApiKey,
    signOut,
    showToast,
  };
}
