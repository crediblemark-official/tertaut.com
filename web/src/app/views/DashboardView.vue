<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { authClient } from "../lib/auth";
import { apiJson, copyText, extractApiError } from "../lib/api";
import AppIcon from "../components/AppIcon.vue";
import GlobalProductsPanel from "../components/dashboard/GlobalProductsPanel.vue";
import GlobalOrdersPayoutPanel from "../components/dashboard/GlobalOrdersPayoutPanel.vue";
import ProductOverviewPanel from "../components/dashboard/ProductOverviewPanel.vue";
import LicensingPanel from "../components/dashboard/LicensingPanel.vue";
import BillingPanel from "../components/dashboard/BillingPanel.vue";
import MigratorPanel from "../components/dashboard/MigratorPanel.vue";
import ResellersDomainsPanel from "../components/dashboard/ResellersDomainsPanel.vue";
import AuditMeteringPanel from "../components/dashboard/AuditMeteringPanel.vue";
import EnterpriseLabPanel from "../components/dashboard/EnterpriseLabPanel.vue";
import PricingPlansPanel from "../components/dashboard/PricingPlansPanel.vue";
import AirgapSigningPanel from "../components/dashboard/AirgapSigningPanel.vue";
import ProductSettingsGeneralPanel from "../components/dashboard/ProductSettingsGeneralPanel.vue";

type GlobalTab = "products" | "orders" | "payout" | "account";
type WsTab = "overview" | "licenses" | "pricing" | "distribution" | "settings";
type LicenseSubTab = "keys" | "airgap" | "metering" | "resellers";
type DistSubTab = "billing" | "outbound" | "proxy" | "releases";
type SettingsSubTab = "general" | "import" | "domains" | "audit" | "sso";

interface NavItem<T extends string> {
  id: T;
  label: string;
  icon?: string;
  badge?: string | number;
}

const route = useRoute();
const router = useRouter();
const session = authClient.useSession();

const context = ref<"global" | "product">("global");
const activeGlobalTab = ref<GlobalTab>("products");
const selectedProductId = ref<string | null>(null);
const activeWsTab = ref<WsTab>("licenses");
const licenseSubTab = ref<LicenseSubTab>("keys");
const distSubTab = ref<DistSubTab>("billing");
const settingsSubTab = ref<SettingsSubTab>("general");
const mobileSidebarOpen = ref(false);

const globalNavItems = computed<NavItem<GlobalTab>[]>(() => [
  { id: "products", label: "Produk", icon: "layers" },
  { id: "orders", label: "Pesanan", icon: "receipt", badge: licenses.value.length },
  { id: "payout", label: "Payout", icon: "landmark" },
  { id: "account", label: "Akun & Billing", icon: "sliders" },
]);

const wsNavItems: NavItem<WsTab>[] = [
  { id: "overview", label: "Ringkasan", icon: "activity" },
  { id: "licenses", label: "Lisensi", icon: "key" },
  { id: "pricing", label: "Harga & Kupon", icon: "receipt" },
  { id: "distribution", label: "Distribusi & Webhook", icon: "plug", badge: "BETA" },
  { id: "settings", label: "Pengaturan", icon: "settings" },
];

const licenseSubTabs: NavItem<LicenseSubTab>[] = [
  { id: "keys", label: "Kunci & Perangkat" },
  { id: "airgap", label: "Air-Gap & Signing Key" },
  { id: "metering", label: "Metering & Kredit", badge: "BETA" },
  { id: "resellers", label: "Reseller & Seat" },
];

const distSubTabs: NavItem<DistSubTab>[] = [
  { id: "billing", label: "Payment Webhook" },
  { id: "outbound", label: "Outbound Webhook", badge: "BETA" },
  { id: "proxy", label: "Package Proxy" },
  { id: "releases", label: "Releases & Updater", badge: "BETA" },
];

const settingsSubTabs: NavItem<SettingsSubTab>[] = [
  { id: "general", label: "Umum & Harga Default" },
  { id: "import", label: "Impor / Migrator" },
  { id: "domains", label: "Custom Domain" },
  { id: "audit", label: "Audit Log" },
  { id: "sso", label: "SAML & SCIM", badge: "LAB" },
];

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

const planLabelMap: Record<string, string> = {
  free: "Free ($0)",
  indie_pro: "Indie Pro ($29)",
  scale: "Scale ($99)",
  enterprise: "Enterprise ($399)",
};
const currentPlanLabel = computed(
  () => planLabelMap[String(accountPlan.value?.planTier || "free")] || "Free ($0)"
);
const currentActivations = computed(() => Number(accountPlan.value?.usage?.activeActivations ?? 0));
const currentMaxActivations = computed(
  () => accountPlan.value?.usage?.maxActiveActivations ?? null
);

// Modals, One-time API Key & Toast
const showNewProductModal = ref(false);
const newProdName = ref("");
const newProdSlug = ref("");
const newProdType = ref("desktop_onprem");
const newProdPrice = ref(299000);
const newProdCurrency = ref("IDR");
const creatingProd = ref(false);
const createdApiKeyReveal = ref<{ appId: string; name: string; apiKey: string } | null>(null);

const showCmdModal = ref(false);
const cmdQuery = ref("");
const cmdActiveIdx = ref(0);
const toastMsg = ref("");
const toastVariant = ref<"success" | "error">("success");
let toastTimer: any = null;

function showToast(msg: string, variant: "success" | "error" = "success") {
  toastMsg.value = msg;
  toastVariant.value = variant;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (toastMsg.value = ""), 3200);
}

const selectedProduct = computed(
  () => products.value.find((p) => p.id === selectedProductId.value) || null
);

const productLicenses = computed(() =>
  licenses.value.filter((l) => l.appId === selectedProductId.value)
);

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
      label: "Menu: Pesanan",
      sub: "Transaksi & lisensi terbit",
      action: () => switchGlobal("orders"),
    },
    {
      label: "Menu: Payout",
      sub: "Konektor MoR lokal & global",
      action: () => switchGlobal("payout"),
    },
    {
      label: "Menu: Akun & Billing",
      sub: "Info paket & sesi",
      action: () => switchGlobal("account"),
    },
  ];
  return base.filter((x) => x.label.toLowerCase().includes(q) || x.sub.toLowerCase().includes(q));
});

watch(cmdItems, () => {
  cmdActiveIdx.value = 0;
});

function syncStateFromRoute() {
  const path = route.path;
  const appId = typeof route.params.appId === "string" ? route.params.appId : null;
  const tabParam = typeof route.params.tab === "string" ? route.params.tab : "overview";

  if (appId) {
    context.value = "product";
    const changedProduct = selectedProductId.value !== appId;
    selectedProductId.value = appId;
    const mappedParam =
      tabParam === "integrations" || tabParam === "enterprise" ? "distribution" : tabParam;
    const validTabs: WsTab[] = ["overview", "licenses", "pricing", "distribution", "settings"];
    activeWsTab.value = validTabs.includes(mappedParam as WsTab)
      ? (mappedParam as WsTab)
      : "overview";
    if (changedProduct) {
      void fetchProductContextData(appId);
    }
    return;
  }

  context.value = "global";
  if (path.endsWith("/orders")) activeGlobalTab.value = "orders";
  else if (path.endsWith("/payouts")) activeGlobalTab.value = "payout";
  else if (path.endsWith("/billing")) activeGlobalTab.value = "account";
  else activeGlobalTab.value = "products";
}

watch(
  () => route.fullPath,
  () => syncStateFromRoute(),
  { immediate: true }
);

function switchGlobal(tab: GlobalTab) {
  mobileSidebarOpen.value = false;
  const pathMap: Record<GlobalTab, string> = {
    products: "/dashboard/products",
    orders: "/dashboard/orders",
    payout: "/dashboard/payouts",
    account: "/dashboard/billing",
  };
  router.push(pathMap[tab]);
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
    // non-fatal background metadata load
  }
}

async function openWorkspace(pid: string, tab: WsTab = "licenses") {
  mobileSidebarOpen.value = false;
  await router.push(`/dashboard/p/${encodeURIComponent(pid)}/${tab}`);
}

function switchWs(tab: WsTab) {
  mobileSidebarOpen.value = false;
  if (!selectedProductId.value) return;
  router.push(`/dashboard/p/${encodeURIComponent(selectedProductId.value)}/${tab}`);
}

async function copyEd25519Key() {
  if (!publicKey.value) return;
  if (await copyText(publicKey.value)) {
    showToast(`Ed25519 Key (${selectedProductId.value}) disalin`);
  }
}

async function copyNewApiKey() {
  if (!createdApiKeyReveal.value) return;
  if (await copyText(createdApiKeyReveal.value.apiKey)) {
    showToast("S2S API Key produk disalin");
  }
}

async function createProduct() {
  creatingProd.value = true;
  try {
    const slug =
      newProdSlug.value.trim() ||
      newProdName.value
        .trim()
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, "-");
    const data = await apiJson<any>("/v1/products", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: newProdName.value.trim(),
        slug,
        appType: newProdType.value,
        priceCents: newProdPrice.value,
        currency: newProdCurrency.value,
      }),
    });
    showNewProductModal.value = false;
    newProdName.value = "";
    newProdSlug.value = "";
    if (data.apiKey) {
      createdApiKeyReveal.value = {
        appId: data.id,
        name: data.name,
        apiKey: data.apiKey,
      };
    }
    await loadOverview();
    showToast(`Produk ${data.name} (${data.id}) dibuat`);
    await openWorkspace(data.id, "overview");
  } catch (e: any) {
    showToast(extractApiError(e?.message, "Gagal membuat produk"), "error");
  } finally {
    creatingProd.value = false;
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

    const [pRes, lRes, uRes, cRes, rRes, dRes, aRes, mRes, planRes, ledgerRes, payoutRes, hRes] =
      responses;
    if (pRes.ok) products.value = (await pRes.json()).products || [];
    if (lRes.ok) licenses.value = (await lRes.json()).licenses || [];
    if (uRes.ok) upstreams.value = (await uRes.json()).upstreams || [];
    if (cRes.ok) connectors.value = (await cRes.json()).connectors || [];
    if (rRes.ok) resellers.value = (await rRes.json()).resellers || [];
    if (dRes.ok) domains.value = (await dRes.json()).domains || [];
    if (aRes.ok && context.value === "global") auditLogs.value = (await aRes.json()).logs || [];
    if (mRes.ok && context.value === "global")
      meteringMetrics.value = (await mRes.json()).metrics || [];
    if (planRes.ok) accountPlan.value = await planRes.json();
    if (ledgerRes.ok) ledgerEntries.value = (await ledgerRes.json()).entries || [];
    if (payoutRes.ok) payoutSummary.value = await payoutRes.json();
    if (hRes.ok) engineHealth.value = await hRes.json();

    if (selectedProductId.value && context.value === "product") {
      await fetchProductContextData(selectedProductId.value);
    }
  } catch (e: any) {
    loadError.value = extractApiError(e?.message, "Gagal memuat data workspace");
  } finally {
    loading.value = false;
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
    if (e.key === "ArrowDown") {
      e.preventDefault();
      if (cmdItems.value.length > 0) {
        cmdActiveIdx.value = (cmdActiveIdx.value + 1) % cmdItems.value.length;
      }
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (cmdItems.value.length > 0) {
        cmdActiveIdx.value =
          (cmdActiveIdx.value - 1 + cmdItems.value.length) % cmdItems.value.length;
      }
    } else if (e.key === "Enter") {
      const target = cmdItems.value[cmdActiveIdx.value];
      if (target) {
        e.preventDefault();
        showCmdModal.value = false;
        target.action();
      }
    }
    return;
  }

  if (showNewProductModal.value || e.metaKey || e.ctrlKey || e.altKey) return;
  const tag = (document.activeElement?.tagName || "").toUpperCase();
  if (["INPUT", "TEXTAREA", "SELECT"].includes(tag)) return;
  if (context.value === "global" && activeGlobalTab.value === "products") {
    const idx = parseInt(e.key, 10);
    if (idx >= 1 && idx <= products.value.length) {
      openWorkspace(products.value[idx - 1].id);
    }
  }
}

onMounted(() => {
  loadOverview();
  window.addEventListener("keydown", handleKeydown);
});

onBeforeUnmount(() => {
  window.removeEventListener("keydown", handleKeydown);
});
</script>

<template>
  <div class="flex min-h-screen flex-col bg-[#FAF8F5] text-zinc-950 antialiased">
    <!-- 52px Hairline x Neobrutalism Topbar -->
    <header
      class="sticky top-0 z-30 h-13 shrink-0 border-b border-zinc-900/15 bg-white/95 backdrop-blur-sm"
    >
      <div class="flex h-13 items-center justify-between gap-3 px-4 py-2 sm:px-6">
        <div class="flex min-w-0 items-center gap-2.5 text-sm">
          <button
            @click="mobileSidebarOpen = !mobileSidebarOpen"
            class="-ml-1.5 inline-flex min-h-[40px] min-w-[40px] items-center justify-center border border-zinc-900/20 bg-white text-zinc-700 hover:border-zinc-950 hover:text-zinc-950 lg:hidden"
            aria-label="Toggle menu navigasi"
          >
            <AppIcon name="menu" :size="18" />
          </button>
          <button
            @click="switchGlobal('products')"
            class="flex shrink-0 items-center gap-2 transition-opacity hover:opacity-80"
          >
            <span
              class="flex h-7 w-7 items-center justify-center border-2 border-zinc-950 bg-amber-300 text-xs font-bold tracking-tighter text-zinc-950 shadow-[2px_2px_0_#09090b]"
            >
              T
            </span>
            <span class="text-sm font-bold tracking-tight text-zinc-950">Tertaut</span>
          </button>
          <span
            v-if="context === 'product' && selectedProduct"
            class="flex min-w-0 items-center gap-2 text-sm"
          >
            <span class="text-zinc-300">/</span>
            <span class="truncate font-semibold text-zinc-950">{{ selectedProduct.name }}</span>
            <span class="hidden font-mono text-[11px] text-zinc-500 sm:inline">{{
              selectedProduct.id
            }}</span>
          </span>
        </div>

        <div class="flex shrink-0 items-center gap-2">
          <button
            @click="
              showCmdModal = true;
              cmdQuery = '';
            "
            class="hidden min-h-[38px] items-center gap-2 border border-zinc-900/20 bg-white px-2.5 py-1 text-xs text-zinc-600 transition-colors hover:border-zinc-950 hover:text-zinc-950 sm:inline-flex"
          >
            <AppIcon name="search" :size="12" />
            <span>Loncat cepat...</span>
            <kbd
              class="border border-zinc-950 bg-amber-100 px-1 py-0.5 font-mono text-[10px] font-bold leading-none text-zinc-950"
              >⌘K</kbd
            >
          </button>

          <button
            v-if="context === 'global'"
            @click="showNewProductModal = true"
            class="brutal-btn min-h-[38px]"
          >
            <AppIcon name="plus" :size="14" />
            <span>Produk Baru</span>
          </button>
          <button v-else @click="copyEd25519Key" class="brutal-btn-secondary min-h-[38px]">
            <AppIcon name="key" :size="14" />
            <span class="hidden sm:inline">Salin Ed25519 Key</span>
            <span class="sm:hidden">Key</span>
          </button>

          <button
            @click="signOut"
            class="brutal-btn-secondary min-h-[38px] px-3"
            title="Keluar dari console"
          >
            Keluar
          </button>
        </div>
      </div>
    </header>

    <!-- Mobile Backdrop -->
    <div
      v-if="mobileSidebarOpen"
      @click="mobileSidebarOpen = false"
      class="fixed inset-0 z-30 bg-zinc-950/30 lg:hidden"
    ></div>

    <!-- Body: Contextual Sidebar + Main Content -->
    <div class="relative flex min-h-0 flex-1">
      <aside
        :class="mobileSidebarOpen ? 'flex' : 'hidden lg:flex'"
        class="fixed left-0 top-[53px] z-40 h-[calc(100vh-53px)] w-60 shrink-0 flex-col border-r border-zinc-900/15 bg-white lg:sticky"
      >
        <!-- Global Navigation -->
        <nav v-if="context === 'global'" class="flex-1 space-y-1 p-3">
          <div
            class="px-2.5 py-1.5 font-mono text-[10px] font-bold uppercase tracking-widest text-zinc-400"
          >
            Workspace Akun
          </div>
          <button
            v-for="item in globalNavItems"
            :key="item.id"
            @click="switchGlobal(item.id)"
            :class="
              activeGlobalTab === item.id
                ? 'border-2 border-zinc-950 bg-amber-300 font-bold text-zinc-950 shadow-[2px_2px_0_#09090b]'
                : 'border-2 border-transparent text-zinc-700 hover:bg-zinc-100 hover:text-zinc-950'
            "
            class="flex min-h-[40px] w-full items-center justify-between px-2.5 py-1.5 text-xs font-medium transition-colors"
          >
            <span class="flex items-center gap-2.5">
              <AppIcon :name="item.icon as any" :size="14" />
              <span>{{ item.label }}</span>
            </span>
            <span
              v-if="item.badge !== undefined"
              class="font-mono text-[11px] font-bold tabular-nums"
            >
              {{ item.badge }}
            </span>
          </button>
        </nav>

        <!-- Product Workspace Navigation -->
        <nav v-else class="flex-1 space-y-1 p-3">
          <button
            @click="switchGlobal('products')"
            class="brutal-btn-secondary mb-3 w-full justify-start"
          >
            <AppIcon name="arrow-left" :size="14" />
            <span>Semua Produk</span>
          </button>
          <div
            class="truncate px-2.5 py-1 font-mono text-[10px] font-bold uppercase tracking-widest text-zinc-400"
          >
            {{ selectedProduct?.name }}
          </div>
          <button
            v-for="item in wsNavItems"
            :key="item.id"
            @click="switchWs(item.id)"
            :class="
              activeWsTab === item.id
                ? 'border-2 border-zinc-950 bg-amber-300 font-bold text-zinc-950 shadow-[2px_2px_0_#09090b]'
                : 'border-2 border-transparent text-zinc-700 hover:bg-zinc-100 hover:text-zinc-950'
            "
            class="flex min-h-[40px] w-full items-center justify-between px-2.5 py-1.5 text-xs font-medium transition-colors"
          >
            <span class="flex items-center gap-2.5">
              <AppIcon :name="item.icon as any" :size="14" />
              <span>{{ item.label }}</span>
            </span>
            <span v-if="item.badge" class="brutal-badge-beta">{{ item.badge }}</span>
          </button>
        </nav>

        <!-- Sidebar Quota Footer -->
        <div
          class="space-y-1.5 border-t border-zinc-900/15 bg-zinc-50 p-3.5 text-[11px] text-zinc-600"
        >
          <div class="flex items-center justify-between">
            <span>Paket</span>
            <span class="font-bold text-zinc-950">{{ currentPlanLabel }}</span>
          </div>
          <div class="flex items-center justify-between">
            <span>Aktivasi</span>
            <span class="font-mono font-semibold tabular-nums text-zinc-800"
              >{{ currentActivations }} / {{ currentMaxActivations ?? "∞" }}</span
            >
          </div>
          <div class="h-1.5 w-full overflow-hidden border border-zinc-950 bg-white">
            <div
              class="h-full bg-amber-400"
              :style="{
                width: `${
                  currentMaxActivations
                    ? Math.min(100, Math.max(4, (currentActivations / currentMaxActivations) * 100))
                    : 15
                }%`,
              }"
            ></div>
          </div>
        </div>
      </aside>

      <!-- Main Workspace Canvas -->
      <main class="min-w-0 max-w-6xl flex-1 px-4 py-7 sm:px-8">
        <!-- One-time S2S API Key Reveal Banner -->
        <div
          v-if="createdApiKeyReveal"
          class="mb-6 border-2 border-zinc-950 bg-amber-100 p-4 text-xs shadow-[3px_3px_0_#09090b]"
        >
          <div class="flex flex-wrap items-start justify-between gap-3">
            <div>
              <p class="font-bold text-zinc-950">
                Simpan S2S API Key untuk {{ createdApiKeyReveal.name }} (tampil satu kali)
              </p>
              <p class="mt-1 font-mono font-semibold text-zinc-900">
                {{ createdApiKeyReveal.apiKey }}
              </p>
            </div>
            <div class="flex items-center gap-2">
              <button type="button" @click="copyNewApiKey" class="brutal-btn-amber min-h-[36px]">
                Salin Key
              </button>
              <button
                type="button"
                @click="createdApiKeyReveal = null"
                class="brutal-btn-secondary min-h-[36px]"
              >
                Tutup
              </button>
            </div>
          </div>
        </div>

        <div
          role="alert"
          aria-live="polite"
          v-if="loadError"
          class="mb-6 border-2 border-rose-600 bg-rose-50 p-3 text-xs font-medium text-rose-800"
        >
          {{ loadError }}
        </div>

        <!-- GLOBAL VIEWS -->
        <template v-if="context === 'global'">
          <GlobalProductsPanel
            v-if="activeGlobalTab === 'products'"
            :products="products"
            :licenses="licenses"
            :connectors="connectors"
            :loading="loading"
            :engineHealth="engineHealth"
            @openProduct="openWorkspace"
            @newProduct="showNewProductModal = true"
          />
          <GlobalOrdersPayoutPanel
            v-else
            :tab="activeGlobalTab"
            :products="products"
            :licenses="licenses"
            :connectors="connectors"
            :ledgerEntries="ledgerEntries"
            :payoutSummary="payoutSummary"
            :accountPlan="accountPlan"
            :userEmail="session.data?.user?.email"
            :emailVerified="Boolean(session.data?.user?.emailVerified)"
            @toast="showToast"
            @planUpdated="loadOverview"
            @openProduct="(aid) => openWorkspace(aid, 'licenses')"
          />
        </template>

        <!-- PRODUCT WORKSPACE VIEWS -->
        <template v-else-if="selectedProduct">
          <ProductOverviewPanel
            v-if="activeWsTab === 'overview'"
            :appId="selectedProduct.id"
            :appType="selectedProduct.appType"
            :priceCents="selectedProduct.priceCents"
            :currency="selectedProduct.currency"
            :activeLicensesCount="productLicenses.filter((l) => l.status === 'ACTIVE').length"
            :connectorsCount="activeConnectorsCount"
            :publicKey="publicKey"
            :apiKeyPreview="selectedProduct.apiKeyPreview || ''"
            :revealedApiKey="
              createdApiKeyReveal?.appId === selectedProduct.id
                ? (createdApiKeyReveal?.apiKey ?? '')
                : ''
            "
            :sandboxMode="Boolean(accountPlan?.sandboxMode || engineHealth?.sandboxMode)"
            @copyKey="copyEd25519Key"
            @goLicenses="switchWs('licenses')"
            @simulated="
              (m) => {
                showToast(m);
                loadOverview();
              }
            "
            @error="(m) => showToast(m, 'error')"
            @toast="(m, v) => showToast(m, v)"
            @apiKeyRotated="
              (payload) => {
                if (!selectedProduct) return;
                selectedProduct.apiKeyPreview = payload.apiKeyPreview;
                createdApiKeyReveal = {
                  appId: selectedProduct.id,
                  name: selectedProduct.name,
                  apiKey: payload.apiKey,
                };
              }
            "
          />

          <!-- UNIFIED LICENSING HUB -->
          <div v-else-if="activeWsTab === 'licenses'" class="space-y-6">
            <div class="flex flex-wrap gap-2 border-b border-zinc-900/15 pb-4">
              <button
                v-for="sub in licenseSubTabs"
                :key="sub.id"
                @click="licenseSubTab = sub.id"
                :class="licenseSubTab === sub.id ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
              >
                <span>{{ sub.label }}</span>
                <span v-if="sub.badge" class="brutal-badge-beta">{{ sub.badge }}</span>
              </button>
            </div>

            <LicensingPanel
              v-if="licenseSubTab === 'keys'"
              :appId="selectedProduct.id"
              :publicKey="publicKey"
              :licenses="productLicenses"
              @refresh="loadOverview"
              @toast="showToast"
            />
            <AirgapSigningPanel
              v-else-if="licenseSubTab === 'airgap'"
              :appId="selectedProduct.id"
              :publicKey="publicKey"
              @toast="showToast"
              @keyRotated="(k) => (publicKey = k)"
            />
            <div v-else-if="licenseSubTab === 'metering'" class="space-y-8">
              <AuditMeteringPanel
                section="metering"
                :meteringMetrics="meteringMetrics"
                :auditLogs="auditLogs"
              />
              <EnterpriseLabPanel mode="wallets" :appId="selectedProduct.id" @toast="showToast" />
            </div>
            <ResellersDomainsPanel
              v-else
              section="resellers"
              :appId="selectedProduct.id"
              :resellers="resellers"
              :domains="domains"
              @refresh="loadOverview"
              @toast="showToast"
            />
          </div>

          <PricingPlansPanel
            v-else-if="activeWsTab === 'pricing'"
            :appId="selectedProduct.id"
            @toast="showToast"
          />

          <!-- DISTRIBUTION & WEBHOOKS -->
          <div v-else-if="activeWsTab === 'distribution'" class="space-y-6">
            <div class="flex flex-wrap gap-2 border-b border-zinc-900/15 pb-4">
              <button
                v-for="sub in distSubTabs"
                :key="sub.id"
                @click="distSubTab = sub.id"
                :class="distSubTab === sub.id ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
              >
                <span>{{ sub.label }}</span>
                <span v-if="sub.badge" class="brutal-badge-beta">{{ sub.badge }}</span>
              </button>
            </div>
            <BillingPanel
              v-if="distSubTab === 'billing'"
              :appId="selectedProduct.id"
              :connectors="connectors"
              @refresh="loadOverview"
              @toast="showToast"
            />
            <EnterpriseLabPanel
              v-else-if="distSubTab === 'outbound'"
              mode="webhooks"
              :appId="selectedProduct.id"
              @toast="showToast"
            />
            <LicensingPanel
              v-else-if="distSubTab === 'proxy'"
              proxyOnly
              :appId="selectedProduct.id"
              :publicKey="publicKey"
              :licenses="productLicenses"
              :upstreams="upstreams"
              @refresh="loadOverview"
              @toast="showToast"
            />
            <EnterpriseLabPanel
              v-else
              mode="releases"
              :appId="selectedProduct.id"
              @toast="showToast"
            />
          </div>

          <!-- SETTINGS & SECURITY -->
          <div v-else class="space-y-6">
            <div class="flex flex-wrap gap-2 border-b border-zinc-900/15 pb-4">
              <button
                v-for="sub in settingsSubTabs"
                :key="sub.id"
                @click="settingsSubTab = sub.id"
                :class="settingsSubTab === sub.id ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
              >
                <span>{{ sub.label }}</span>
                <span v-if="sub.badge" class="brutal-badge-lab">{{ sub.badge }}</span>
              </button>
            </div>
            <ProductSettingsGeneralPanel
              v-if="settingsSubTab === 'general'"
              :product="selectedProduct"
              @toast="showToast"
              @updated="loadOverview"
              @deleted="
                () => {
                  loadOverview();
                  switchGlobal('products');
                }
              "
            />
            <MigratorPanel
              v-else-if="settingsSubTab === 'import'"
              :appId="selectedProduct.id"
              @refresh="loadOverview"
              @toast="showToast"
            />
            <ResellersDomainsPanel
              v-else-if="settingsSubTab === 'domains'"
              section="domains"
              :appId="selectedProduct.id"
              :resellers="resellers"
              :domains="domains"
              @refresh="loadOverview"
              @toast="showToast"
            />
            <AuditMeteringPanel
              v-else-if="settingsSubTab === 'audit'"
              section="audit"
              :meteringMetrics="meteringMetrics"
              :auditLogs="auditLogs"
            />
            <EnterpriseLabPanel v-else mode="sso" :appId="selectedProduct.id" @toast="showToast" />
          </div>
        </template>
      </main>
    </div>

    <!-- Command Palette (⌘K) -->
    <div
      v-if="showCmdModal"
      role="dialog"
      aria-modal="true"
      aria-label="Command Palette"
      @click.self="showCmdModal = false"
      class="fixed inset-0 z-50 flex items-start justify-center bg-zinc-950/40 p-4 pt-20"
    >
      <div class="brutal-card w-full max-w-md overflow-hidden">
        <div class="flex items-center gap-2 border-b border-zinc-900/15 px-3.5 py-2.5">
          <AppIcon name="search" :size="15" class="text-zinc-500" />
          <input
            v-model="cmdQuery"
            autofocus
            type="text"
            placeholder="Cari produk atau menu (Pesanan, Payout)..."
            class="flex-1 text-sm focus:outline-none"
          />
          <button
            @click="showCmdModal = false"
            aria-label="Tutup Command Palette"
            class="border border-zinc-950 bg-zinc-100 px-1.5 py-0.5 font-mono text-[10px] font-bold text-zinc-700"
          >
            ESC
          </button>
        </div>
        <div class="max-h-64 divide-y divide-zinc-900/15 overflow-y-auto text-xs">
          <div v-if="cmdItems.length === 0" class="px-3.5 py-4 text-center text-zinc-500">
            Tidak ada hasil.
          </div>
          <button
            v-for="(item, idx) in cmdItems"
            :key="idx"
            @click="
              showCmdModal = false;
              item.action();
            "
            :class="idx === cmdActiveIdx ? 'bg-amber-100' : 'hover:bg-zinc-50'"
            class="flex min-h-[42px] w-full items-center justify-between px-3.5 py-2 text-left"
          >
            <span class="font-semibold text-zinc-950">{{ item.label }}</span>
            <span class="font-mono text-[11px] text-zinc-500">{{ item.sub }}</span>
          </button>
        </div>
      </div>
    </div>

    <!-- New Product Modal -->
    <div
      v-if="showNewProductModal"
      role="dialog"
      aria-modal="true"
      aria-labelledby="new-prod-title"
      @click.self="showNewProductModal = false"
      class="fixed inset-0 z-50 flex items-center justify-center bg-zinc-950/40 p-4"
    >
      <div class="brutal-card w-full max-w-md overflow-hidden">
        <div class="flex items-center justify-between border-b border-zinc-900/15 px-5 py-3.5">
          <h3 id="new-prod-title" class="text-sm font-bold text-zinc-950">Buat Produk Baru</h3>
          <button
            @click="showNewProductModal = false"
            aria-label="Tutup modal produk baru"
            class="inline-flex min-h-[36px] min-w-[36px] items-center justify-center border border-zinc-900/20 text-zinc-600 hover:border-zinc-950 hover:text-zinc-950"
          >
            <AppIcon name="close" :size="15" />
          </button>
        </div>
        <form @submit.prevent="createProduct" class="space-y-4 p-5 text-sm">
          <div>
            <label for="np-name" class="mb-1 block text-xs font-semibold text-zinc-700"
              >Nama Produk / Aplikasi</label
            >
            <input
              id="np-name"
              v-model="newProdName"
              type="text"
              required
              placeholder="Contoh: Studio Audio Pro"
              class="brutal-input"
            />
          </div>
          <div>
            <label for="np-slug" class="mb-1 block text-xs font-semibold text-zinc-700"
              >Slug (Opsional)</label
            >
            <input
              id="np-slug"
              v-model="newProdSlug"
              type="text"
              placeholder="studio-audio-pro"
              class="brutal-input font-mono"
            />
          </div>
          <div class="grid grid-cols-2 gap-3">
            <div>
              <label for="np-price" class="mb-1 block text-xs font-semibold text-zinc-700"
                >Harga Default</label
              >
              <input
                id="np-price"
                v-model.number="newProdPrice"
                type="number"
                min="0"
                class="brutal-input font-mono"
              />
            </div>
            <div>
              <label for="np-cur" class="mb-1 block text-xs font-semibold text-zinc-700"
                >Mata Uang</label
              >
              <select id="np-cur" v-model="newProdCurrency" class="brutal-input">
                <option value="IDR">IDR</option>
                <option value="USD">USD (cents)</option>
              </select>
            </div>
          </div>
          <div>
            <label for="np-type" class="mb-1 block text-xs font-semibold text-zinc-700"
              >Tipe Produk</label
            >
            <select id="np-type" v-model="newProdType" class="brutal-input">
              <option value="desktop_onprem">Desktop / Plugin / AI Lokal</option>
              <option value="saas_web">Web / SaaS / Self-Hosted</option>
            </select>
          </div>
          <div class="flex justify-end gap-2 pt-2">
            <button type="button" @click="showNewProductModal = false" class="brutal-btn-secondary">
              Batal
            </button>
            <button type="submit" :disabled="creatingProd" class="brutal-btn">
              {{ creatingProd ? "Membuat..." : "Buat Workspace" }}
            </button>
          </div>
        </form>
      </div>
    </div>

    <!-- Toast -->
    <div
      v-if="toastMsg"
      role="status"
      aria-live="polite"
      class="fixed bottom-5 right-5 z-50 flex items-center gap-2 border-2 px-4 py-2.5 text-xs font-semibold shadow-[3px_3px_0_#09090b]"
      :class="
        toastVariant === 'error'
          ? 'border-zinc-950 bg-rose-600 text-white'
          : 'border-zinc-950 bg-zinc-950 text-white'
      "
    >
      <span
        class="h-2 w-2 rounded-full"
        :class="toastVariant === 'error' ? 'bg-amber-300' : 'bg-emerald-400'"
      ></span>
      <span>{{ toastMsg }}</span>
    </div>
  </div>
</template>
