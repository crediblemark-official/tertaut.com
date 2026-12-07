<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { authClient } from "../lib/auth";
import AppIcon from "../components/AppIcon.vue";
import GlobalProductsPanel from "../components/dashboard/GlobalProductsPanel.vue";
import GlobalOrdersPayoutPanel from "../components/dashboard/GlobalOrdersPayoutPanel.vue";
import ProductOverviewPanel from "../components/dashboard/ProductOverviewPanel.vue";
import LicensingPanel from "../components/dashboard/LicensingPanel.vue";
import BillingPanel from "../components/dashboard/BillingPanel.vue";
import MigratorPanel from "../components/dashboard/MigratorPanel.vue";
import ResellersDomainsPanel from "../components/dashboard/ResellersDomainsPanel.vue";
import AuditMeteringPanel from "../components/dashboard/AuditMeteringPanel.vue";

type GlobalTab = "products" | "orders" | "payout" | "account";
type WsTab = "overview" | "licenses" | "integrations" | "settings";

const session = authClient.useSession();
const context = ref<"global" | "product">("global");
const activeGlobalTab = ref<GlobalTab>("products");
const selectedProductId = ref<string | null>(null);
const activeWsTab = ref<WsTab>("licenses");
const integrationSubTab = ref<"billing" | "proxy" | "migrator">("billing");
const mobileSidebarOpen = ref(false);

const loading = ref(true);
const loadError = ref("");
const publicKey = ref("");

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
  usage: { activeActivations: 0, maxActiveActivations: 250, productsCount: 0, maxProducts: 1 },
});
const ledgerEntries = ref<any[]>([]);

const planLabelMap: Record<string, string> = {
  free: "Free ($0)",
  indie_pro: "Indie Pro ($29)",
  scale: "Scale ($99)",
  enterprise: "Enterprise ($399)",
};
const currentPlanLabel = computed(
  () => planLabelMap[String(accountPlan.value?.planTier || "free")] || "Free ($0)"
);
const currentMaxActivations = computed(
  () => accountPlan.value?.usage?.maxActiveActivations ?? null
);

// Modals & Toast
const showNewProductModal = ref(false);
const newProdName = ref("");
const newProdSlug = ref("");
const newProdType = ref("desktop_onprem");
const creatingProd = ref(false);

const showCmdModal = ref(false);
const cmdQuery = ref("");
const toastMsg = ref("");
let toastTimer: any = null;

function showToast(msg: string) {
  toastMsg.value = msg;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (toastMsg.value = ""), 2600);
}

const selectedProduct = computed(
  () => products.value.find((p) => p.id === selectedProductId.value) || null
);

const productLicenses = computed(() =>
  licenses.value.filter((l) => l.appId === selectedProductId.value)
);

const productAuditLogs = computed(() =>
  auditLogs.value.filter((a) => !a.appId || a.appId === selectedProductId.value)
);

const totalActiveLicenses = computed(
  () => licenses.value.filter((l) => l.status === "ACTIVE").length
);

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

function switchGlobal(tab: GlobalTab) {
  context.value = "global";
  activeGlobalTab.value = tab;
  mobileSidebarOpen.value = false;
}

async function openWorkspace(pid: string) {
  selectedProductId.value = pid;
  context.value = "product";
  activeWsTab.value = "licenses";
  mobileSidebarOpen.value = false;
  publicKey.value = "";
  const res = await fetch(`/v1/products/${encodeURIComponent(pid)}/public-key`);
  if (res.ok) {
    publicKey.value = (await res.json()).publicKeyB64;
  }
}

function switchWs(tab: WsTab) {
  context.value = "product";
  activeWsTab.value = tab;
  mobileSidebarOpen.value = false;
}

function copyEd25519Key() {
  if (!publicKey.value) return;
  navigator.clipboard.writeText(publicKey.value);
  showToast(`Ed25519 Key (${selectedProductId.value}) disalin`);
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
    const res = await fetch("/v1/products", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: newProdName.value.trim(),
        slug,
        appType: newProdType.value,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal membuat produk");
    showNewProductModal.value = false;
    newProdName.value = "";
    newProdSlug.value = "";
    await loadOverview();
    showToast(`Produk ${data.name} (${data.id}) dibuat`);
    await openWorkspace(data.id);
  } catch (e: any) {
    showToast(e.message);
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
      fetch("/v1/audit-logs?limit=20"),
      fetch("/v1/metering/summary"),
      fetch("/v1/account/plan"),
      fetch("/v1/account/ledger"),
    ]);

    if (responses.some((r) => r.status === 401)) {
      window.location.href = "/login/?redirect=/dashboard/";
      return;
    }

    const [pRes, lRes, uRes, cRes, rRes, dRes, aRes, mRes, planRes, ledgerRes] = responses;
    if (pRes.ok) products.value = (await pRes.json()).products || [];
    if (lRes.ok) licenses.value = (await lRes.json()).licenses || [];
    if (uRes.ok) upstreams.value = (await uRes.json()).upstreams || [];
    if (cRes.ok) connectors.value = (await cRes.json()).connectors || [];
    if (rRes.ok) resellers.value = (await rRes.json()).resellers || [];
    if (dRes.ok) domains.value = (await dRes.json()).domains || [];
    if (aRes.ok) auditLogs.value = (await aRes.json()).logs || [];
    if (mRes.ok) meteringMetrics.value = (await mRes.json()).metrics || [];
    if (planRes.ok) accountPlan.value = await planRes.json();
    if (ledgerRes.ok) ledgerEntries.value = (await ledgerRes.json()).entries || [];
  } catch (e: any) {
    loadError.value = e?.message || "Gagal memuat data workspace";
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
    return;
  }
  if (e.key === "Escape") {
    showCmdModal.value = false;
    showNewProductModal.value = false;
    return;
  }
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
  <div class="flex min-h-screen flex-col bg-white text-zinc-950 antialiased">
    <!-- 48px Hairline Topbar -->
    <header
      class="sticky top-0 z-30 h-12 shrink-0 border-b border-zinc-200 bg-white/95 backdrop-blur-sm"
    >
      <div class="flex h-full items-center justify-between gap-3 px-4 sm:px-6">
        <div class="flex min-w-0 items-center gap-2.5 text-sm">
          <button
            @click="mobileSidebarOpen = !mobileSidebarOpen"
            class="-ml-1.5 rounded p-1.5 text-zinc-500 transition-colors hover:bg-zinc-100 hover:text-zinc-950 lg:hidden"
            aria-label="Menu"
          >
            <AppIcon name="menu" :size="16" />
          </button>
          <button
            @click="switchGlobal('products')"
            class="flex shrink-0 items-center gap-2 transition-opacity hover:opacity-80"
          >
            <span
              class="flex h-6 w-6 items-center justify-center rounded bg-zinc-950 text-xs font-bold tracking-tighter text-white"
            >
              T
            </span>
            <span class="text-sm font-semibold tracking-tight text-zinc-950">Tertaut</span>
          </button>
          <span
            v-if="context === 'product' && selectedProduct"
            class="flex min-w-0 items-center gap-2 text-sm"
          >
            <span class="text-zinc-300">/</span>
            <span class="truncate font-medium text-zinc-950">{{ selectedProduct.name }}</span>
            <span class="hidden font-mono text-[11px] text-zinc-400 sm:inline">{{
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
            class="hidden items-center gap-2 rounded border border-zinc-200 px-2.5 py-1 text-xs text-zinc-500 transition-colors hover:border-zinc-300 hover:text-zinc-950 sm:inline-flex"
          >
            <AppIcon name="search" :size="12" />
            <span>Loncat cepat...</span>
            <kbd
              class="rounded border border-zinc-200 bg-zinc-50 px-1 py-0.5 font-mono text-[10px] leading-none text-zinc-500"
              >⌘K</kbd
            >
          </button>

          <template v-if="context === 'global'">
            <button
              @click="showNewProductModal = true"
              class="inline-flex items-center gap-1.5 rounded bg-zinc-950 px-3 py-1.5 text-xs font-medium text-white transition-colors hover:bg-zinc-800"
            >
              <AppIcon name="plus" :size="14" />
              <span>Produk Baru</span>
            </button>
            <button
              @click="signOut"
              class="rounded border border-zinc-200 px-2.5 py-1.5 text-xs font-medium text-zinc-600 transition-colors hover:border-zinc-400 hover:text-zinc-950"
            >
              Out
            </button>
          </template>
          <template v-else>
            <button
              @click="copyEd25519Key"
              class="inline-flex items-center gap-1.5 rounded border border-zinc-200 px-3 py-1.5 text-xs font-medium text-zinc-800 transition-colors hover:border-zinc-400"
            >
              <AppIcon name="key" :size="14" class="text-zinc-500" />
              <span>Salin Ed25519 Key</span>
            </button>
          </template>
        </div>
      </div>
    </header>

    <!-- Mobile Backdrop -->
    <div
      v-if="mobileSidebarOpen"
      @click="mobileSidebarOpen = false"
      class="fixed inset-0 z-30 bg-zinc-950/20 lg:hidden"
    ></div>

    <!-- Body: Contextual Sidebar + Main Content -->
    <div class="relative flex min-h-0 flex-1">
      <aside
        :class="mobileSidebarOpen ? 'flex' : 'hidden lg:flex'"
        class="fixed left-0 top-12 z-40 h-[calc(100vh-3rem)] w-56 shrink-0 flex-col border-r border-zinc-200 bg-white lg:sticky"
      >
        <!-- Global Navigation -->
        <nav v-if="context === 'global'" class="flex-1 space-y-0.5 p-3">
          <div
            class="px-2.5 py-1.5 text-[10px] font-semibold uppercase tracking-widest text-zinc-400"
          >
            Workspace Akun
          </div>
          <button
            v-for="item in [
              { id: 'products', label: 'Produk', icon: 'layers' },
              { id: 'orders', label: 'Pesanan', icon: 'receipt', badge: licenses.length },
              { id: 'payout', label: 'Payout', icon: 'landmark' },
              { id: 'account', label: 'Akun & Billing', icon: 'sliders' },
            ]"
            :key="item.id"
            @click="switchGlobal(item.id as GlobalTab)"
            :class="
              activeGlobalTab === item.id
                ? 'bg-zinc-100 text-zinc-950'
                : 'text-zinc-600 hover:bg-zinc-50 hover:text-zinc-950'
            "
            class="flex w-full items-center justify-between rounded px-2.5 py-1.5 text-xs font-medium transition-colors"
          >
            <span class="flex items-center gap-2.5">
              <AppIcon :name="item.icon as any" :size="14" />
              <span>{{ item.label }}</span>
            </span>
            <span
              v-if="item.badge !== undefined"
              class="font-mono text-[11px] tabular-nums text-zinc-400"
            >
              {{ item.badge }}
            </span>
          </button>
        </nav>

        <!-- Product Workspace Navigation -->
        <nav v-else class="flex-1 space-y-0.5 p-3">
          <button
            @click="switchGlobal('products')"
            class="mb-3 flex w-full items-center gap-2 rounded border border-zinc-200 px-2.5 py-1.5 text-xs font-medium text-zinc-600 transition-colors hover:bg-zinc-50 hover:text-zinc-950"
          >
            <AppIcon name="arrow-left" :size="14" />
            <span>Semua Produk</span>
          </button>
          <div
            class="truncate px-2.5 py-1 text-[10px] font-semibold uppercase tracking-widest text-zinc-400"
          >
            {{ selectedProduct?.name }}
          </div>
          <button
            v-for="item in [
              { id: 'overview', label: 'Ringkasan', icon: 'activity' },
              { id: 'licenses', label: 'Lisensi', icon: 'key' },
              { id: 'integrations', label: 'Integrasi', icon: 'plug' },
              { id: 'settings', label: 'Pengaturan', icon: 'settings' },
            ]"
            :key="item.id"
            @click="switchWs(item.id as WsTab)"
            :class="
              activeWsTab === item.id
                ? 'bg-zinc-100 text-zinc-950'
                : 'text-zinc-600 hover:bg-zinc-50 hover:text-zinc-950'
            "
            class="flex w-full items-center gap-2.5 rounded px-2.5 py-1.5 text-xs font-medium transition-colors"
          >
            <AppIcon :name="item.icon as any" :size="14" />
            <span>{{ item.label }}</span>
          </button>
        </nav>

        <!-- Sidebar Quota Footer -->
        <div class="space-y-1.5 border-t border-zinc-200 p-3 text-[11px] text-zinc-500">
          <div class="flex items-center justify-between">
            <span>Paket</span>
            <span class="font-medium text-zinc-950">{{ currentPlanLabel }}</span>
          </div>
          <div class="flex items-center justify-between">
            <span>Aktivasi</span>
            <span class="font-mono tabular-nums text-zinc-700"
              >{{ totalActiveLicenses }} / {{ currentMaxActivations ?? "∞" }}</span
            >
          </div>
          <div class="h-1 w-full overflow-hidden rounded-full bg-zinc-100">
            <div
              class="h-1 rounded-full bg-zinc-950"
              :style="{
                width: `${
                  currentMaxActivations
                    ? Math.min(
                        100,
                        Math.max(2, (totalActiveLicenses / currentMaxActivations) * 100)
                      )
                    : 15
                }%`,
              }"
            ></div>
          </div>
        </div>
      </aside>

      <!-- Main Workspace Canvas -->
      <main class="min-w-0 max-w-6xl flex-1 px-4 py-7 sm:px-8">
        <div
          role="alert"
          aria-live="polite"
          v-if="loadError"
          class="mb-6 rounded border border-rose-200 bg-rose-50 p-3 text-xs text-rose-700"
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
            @openProduct="openWorkspace"
            @newProduct="showNewProductModal = true"
          />
          <GlobalOrdersPayoutPanel
            v-else
            :tab="activeGlobalTab"
            :licenses="licenses"
            :connectors="connectors"
            :ledgerEntries="ledgerEntries"
            :accountPlan="accountPlan"
            :userEmail="session.data?.user?.email"
            @toast="showToast"
            @planUpdated="loadOverview"
          />
        </template>

        <!-- PRODUCT WORKSPACE VIEWS -->
        <template v-else-if="selectedProduct">
          <ProductOverviewPanel
            v-if="activeWsTab === 'overview'"
            :appId="selectedProduct.id"
            :appType="selectedProduct.appType"
            :activeLicensesCount="productLicenses.filter((l) => l.status === 'ACTIVE').length"
            :connectorsCount="connectors.length"
            :publicKey="publicKey"
            @copyKey="copyEd25519Key"
            @goLicenses="switchWs('licenses')"
          />

          <LicensingPanel
            v-else-if="activeWsTab === 'licenses'"
            :appId="selectedProduct.id"
            :publicKey="publicKey"
            :licenses="productLicenses"
            @refresh="loadOverview"
            @toast="showToast"
          />

          <div v-else-if="activeWsTab === 'integrations'" class="space-y-6">
            <div class="flex flex-wrap gap-2 border-b border-zinc-200 pb-4">
              <button
                v-for="sub in [
                  { id: 'billing', label: 'Payment Webhook' },
                  { id: 'proxy', label: 'Package Proxy' },
                  { id: 'migrator', label: '1-Click Migrator' },
                ]"
                :key="sub.id"
                @click="integrationSubTab = sub.id as any"
                :class="
                  integrationSubTab === sub.id
                    ? 'bg-zinc-950 text-white'
                    : 'border border-zinc-200 bg-white text-zinc-700'
                "
                class="rounded px-3 py-1.5 text-xs font-medium"
              >
                {{ sub.label }}
              </button>
            </div>
            <BillingPanel
              v-if="integrationSubTab === 'billing'"
              :appId="selectedProduct.id"
              :connectors="connectors"
              @refresh="loadOverview"
            />
            <LicensingPanel
              v-else-if="integrationSubTab === 'proxy'"
              proxyOnly
              :appId="selectedProduct.id"
              :publicKey="publicKey"
              :licenses="productLicenses"
              :upstreams="upstreams"
              @refresh="loadOverview"
              @toast="showToast"
            />
            <MigratorPanel v-else :appId="selectedProduct.id" @refresh="loadOverview" />
          </div>

          <div v-else class="space-y-10">
            <ResellersDomainsPanel
              :appId="selectedProduct.id"
              :resellers="resellers"
              :domains="domains"
              @refresh="loadOverview"
            />
            <AuditMeteringPanel :meteringMetrics="meteringMetrics" :auditLogs="productAuditLogs" />
          </div>
        </template>
      </main>
    </div>

    <!-- Command Palette (⌘K) -->
    <div
      v-if="showCmdModal"
      @click.self="showCmdModal = false"
      class="fixed inset-0 z-50 flex items-start justify-center bg-zinc-950/30 p-4 pt-20"
    >
      <div
        class="w-full max-w-md overflow-hidden rounded-lg border border-zinc-200 bg-white shadow-xl"
      >
        <div class="flex items-center gap-2 border-b border-zinc-200 px-3.5 py-2.5">
          <AppIcon name="search" :size="15" class="text-zinc-400" />
          <input
            v-model="cmdQuery"
            autofocus
            type="text"
            placeholder="Cari produk atau menu (Pesanan, Payout)..."
            class="flex-1 text-sm focus:outline-none"
          />
          <button
            @click="showCmdModal = false"
            class="rounded border border-zinc-200 bg-zinc-50 px-1.5 py-0.5 font-mono text-[10px] text-zinc-500"
          >
            ESC
          </button>
        </div>
        <div class="max-h-64 divide-y divide-zinc-100 overflow-y-auto text-xs">
          <div v-if="cmdItems.length === 0" class="px-3.5 py-4 text-center text-zinc-400">
            Tidak ada hasil.
          </div>
          <button
            v-for="(item, idx) in cmdItems"
            :key="idx"
            @click="
              showCmdModal = false;
              item.action();
            "
            class="flex w-full items-center justify-between px-3.5 py-2.5 text-left hover:bg-zinc-50"
          >
            <span class="font-medium text-zinc-900">{{ item.label }}</span>
            <span class="font-mono text-[11px] text-zinc-400">{{ item.sub }}</span>
          </button>
        </div>
      </div>
    </div>

    <!-- New Product Modal -->
    <div
      v-if="showNewProductModal"
      @click.self="showNewProductModal = false"
      class="fixed inset-0 z-50 flex items-center justify-center bg-zinc-950/30 p-4"
    >
      <div
        class="w-full max-w-md overflow-hidden rounded-lg border border-zinc-200 bg-white shadow-lg"
      >
        <div class="flex items-center justify-between border-b border-zinc-200 px-5 py-3.5">
          <h3 class="text-sm font-semibold text-zinc-950">Buat Produk Baru</h3>
          <button
            @click="showNewProductModal = false"
            class="rounded p-1 text-zinc-400 hover:text-zinc-950"
          >
            <AppIcon name="close" :size="15" />
          </button>
        </div>
        <form @submit.prevent="createProduct" class="space-y-4 p-5 text-sm">
          <div>
            <label class="mb-1 block text-xs font-medium text-zinc-600"
              >Nama Produk / Aplikasi</label
            >
            <input
              v-model="newProdName"
              type="text"
              required
              placeholder="Contoh: Studio Audio Pro"
              class="w-full rounded border border-zinc-200 px-3 py-1.5 text-sm"
            />
          </div>
          <div>
            <label class="mb-1 block text-xs font-medium text-zinc-600">Slug (Opsional)</label>
            <input
              v-model="newProdSlug"
              type="text"
              placeholder="studio-audio-pro"
              class="w-full rounded border border-zinc-200 px-3 py-1.5 font-mono text-sm"
            />
          </div>
          <div>
            <label class="mb-1 block text-xs font-medium text-zinc-600">Tipe Produk</label>
            <select
              v-model="newProdType"
              class="w-full rounded border border-zinc-200 bg-white px-3 py-1.5 text-sm"
            >
              <option value="desktop_onprem">Desktop / Plugin / AI Lokal</option>
              <option value="saas_web">Web / SaaS / Self-Hosted</option>
            </select>
          </div>
          <div class="flex justify-end gap-2 pt-2">
            <button
              type="button"
              @click="showNewProductModal = false"
              class="rounded border border-zinc-200 px-3.5 py-1.5 text-xs font-medium text-zinc-700 hover:bg-zinc-50"
            >
              Batal
            </button>
            <button
              type="submit"
              :disabled="creatingProd"
              class="rounded bg-zinc-950 px-3.5 py-1.5 text-xs font-medium text-white hover:bg-zinc-800"
            >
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
      class="fixed bottom-5 right-5 z-50 flex items-center gap-2 rounded bg-zinc-950 px-3.5 py-2 text-xs font-medium text-white shadow-md"
    >
      <span class="h-1.5 w-1.5 rounded-full bg-emerald-400"></span>
      <span>{{ toastMsg }}</span>
    </div>
  </div>
</template>
