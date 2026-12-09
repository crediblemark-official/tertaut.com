<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "../../../composables/useI18n";
import type { CustomersSubTab, GlobalTab, NavItem, WsTab } from "../../../lib/dashboardNav";
import AppIcon from "../../AppIcon.vue";
import BrandLogo from "../../BrandLogo.vue";
import NavStatusIcon from "./NavStatusIcon.vue";

const { t } = useI18n();

const props = defineProps<{
  context: "global" | "product";
  activeGlobalTab: GlobalTab;
  activeWsTab: WsTab;
  activeMonetizationSubTab?: string;
  activeCustomersSubTab?: CustomersSubTab;
  activeDistSubTab?: string;
  productMode?: string;
  productEnvMode?: "live" | "test";
  switchingMode?: boolean;
  globalNavItems: NavItem<GlobalTab>[];
  wsNavItems: NavItem<WsTab>[];
  customersSubTabs?: NavItem<CustomersSubTab>[];
  selectedProductName?: string;
  mobileOpen: boolean;
  collapsed: boolean;
  planLabel: string;
  activations: number;
  maxActivations: number | null;
}>();

const emit = defineEmits<{
  toggleCollapse: [];
  switchGlobal: [tab: GlobalTab];
  switchWs: [tab: WsTab];
  selectCustomerSub: [tab: CustomersSubTab];
  switchCoupons: [];
  switchTransactions: [];
  switchWebhooks: [];
  switchReleases: [];
  switchProductMode: [mode: "live" | "test"];
  newProduct: [];
  signOut: [];
}>();

interface SidebarEntry {
  id: string;
  labelKey: string;
  icon: string;
  badge?: string | number;
  active: boolean;
  onClick: () => void;
}

const productGroups = computed<{ titleKey: string; items: SidebarEntry[] }[]>(() => {
  const mode = props.productMode || "hybrid";
  const isDesktop = mode === "desktop_licensing" || mode === "hybrid";

  const operational: SidebarEntry[] = [
    {
      id: "overview",
      labelKey: "nav.overview",
      icon: "activity",
      active: props.activeWsTab === "overview",
      onClick: () => emit("switchWs", "overview"),
    },
    {
      id: "monetization",
      labelKey: "nav.monetization",
      icon: "receipt",
      active:
        props.activeWsTab === "monetization" &&
        props.activeMonetizationSubTab !== "coupons" &&
        props.activeMonetizationSubTab !== "transactions",
      onClick: () => emit("switchWs", "monetization"),
    },
    {
      id: "coupons",
      labelKey: "nav.coupons",
      icon: "tag",
      active: props.activeWsTab === "monetization" && props.activeMonetizationSubTab === "coupons",
      onClick: () => emit("switchCoupons"),
    },
    {
      id: "transactions",
      labelKey: "nav.transactions",
      icon: "layers",
      active:
        props.activeWsTab === "monetization" && props.activeMonetizationSubTab === "transactions",
      onClick: () => emit("switchTransactions"),
    },
    {
      id: "customers",
      labelKey: "nav.customers360",
      icon: "users",
      active: props.activeWsTab === "customers",
      onClick: () => emit("selectCustomerSub", "customers"),
    },
  ];
  if (isDesktop) {
    operational.push({
      id: "licensing",
      labelKey: "nav.licensing",
      icon: "key",
      active: props.activeWsTab === "licensing",
      onClick: () => emit("switchWs", "licensing"),
    });
    operational.push({
      id: "releases",
      labelKey: "nav.releasesUpdater",
      icon: "terminal",
      active: props.activeWsTab === "distribution" && props.activeDistSubTab === "releases",
      onClick: () => emit("switchReleases"),
    });
  }

  const integration: SidebarEntry[] = [
    {
      id: "webhooks",
      labelKey: "nav.webhooks",
      icon: "plug",
      active: props.activeWsTab === "distribution" && props.activeDistSubTab === "outbound",
      onClick: () => emit("switchWebhooks"),
    },
    {
      id: "settings",
      labelKey: "nav.settings",
      icon: "settings",
      active: props.activeWsTab === "settings",
      onClick: () => emit("switchWs", "settings"),
    },
  ];

  return [
    { titleKey: "nav.groupOperational", items: operational },
    { titleKey: "nav.groupIntegration", items: integration },
  ];
});
</script>

<template>
  <aside
    :class="[mobileOpen ? 'flex' : 'hidden lg:flex', collapsed ? 'lg:w-20' : 'lg:w-64']"
    class="fixed left-0 top-14 z-40 h-[calc(100vh-3.5rem)] w-64 shrink-0 flex-col border-r-2 border-slate-950 bg-slate-50 transition-[width] duration-150 lg:sticky lg:top-0 lg:h-screen"
  >
    <div
      :class="collapsed ? 'flex-col gap-2.5 px-2 py-3' : 'h-14 justify-between px-4'"
      class="flex shrink-0 items-center border-b-2 border-slate-950 bg-surface"
    >
      <button
        type="button"
        @click="emit('switchGlobal', 'products')"
        class="flex items-center justify-center hover:opacity-85"
      >
        <BrandLogo :size="26" :showWordmark="!collapsed" />
      </button>
      <button
        type="button"
        @click="emit('toggleCollapse')"
        :aria-label="collapsed ? 'Perluas sidebar' : 'Ciutkan sidebar'"
        :class="collapsed ? 'h-9 w-11' : 'min-h-[36px] min-w-[36px]'"
        class="hidden items-center justify-center rounded-none text-slate-700 hover:bg-slate-100 hover:text-slate-950 lg:inline-flex"
      >
        <AppIcon :name="collapsed ? 'chevron-right' : 'chevron-left'" :size="15" />
      </button>
    </div>

    <nav
      v-if="context === 'global'"
      aria-label="Navigasi Workspace"
      :class="collapsed ? 'px-2 py-3' : 'p-3'"
      class="flex-1 space-y-1.5 overflow-y-auto"
    >
      <div
        v-if="!collapsed"
        class="px-2.5 py-1.5 font-mono text-[10px] font-bold uppercase tracking-widest text-slate-600"
      >
        {{ t("nav.sectionAccount") }}
      </div>
      <button
        v-for="item in globalNavItems"
        :key="item.id"
        type="button"
        @click="emit('switchGlobal', item.id)"
        :title="collapsed ? (item.labelKey ? t(item.labelKey) : item.label) : ''"
        :aria-current="activeGlobalTab === item.id ? 'page' : undefined"
        :class="[
          activeGlobalTab === item.id
            ? 'border-2 border-slate-950 bg-amber-400 font-extrabold text-slate-950 wa-btn-neo'
            : 'border-2 border-transparent font-semibold text-slate-700 hover:border-slate-950 hover:bg-surface hover:text-slate-950',
          collapsed ? 'mx-auto w-11 justify-center px-0' : 'w-full justify-between px-3',
        ]"
        class="flex min-h-[44px] items-center rounded-none text-xs transition-colors"
      >
        <span class="flex items-center gap-2.5">
          <AppIcon :name="item.icon as any" :size="16" />
          <span v-if="!collapsed">{{ item.labelKey ? t(item.labelKey) : item.label }}</span>
        </span>
        <span
          v-if="!collapsed && item.badge !== undefined"
          class="font-mono text-[11px] font-bold tabular-nums text-slate-600"
          >{{ item.badge }}</span
        >
      </button>
    </nav>

    <nav
      v-else
      aria-label="Navigasi Produk"
      :class="collapsed ? 'px-2 py-3' : 'p-3'"
      class="flex-1 space-y-3 overflow-y-auto"
    >
      <div v-for="grp in productGroups" :key="grp.titleKey" class="space-y-1">
        <div
          v-if="!collapsed"
          class="px-2.5 pt-1 font-mono text-[10px] font-bold uppercase tracking-widest text-slate-500"
        >
          {{ t(grp.titleKey) }}
        </div>
        <button
          v-for="item in grp.items"
          :key="item.id"
          type="button"
          @click="item.onClick()"
          :title="collapsed ? t(item.labelKey) : ''"
          :aria-current="item.active ? 'page' : undefined"
          :class="[
            item.active
              ? 'border-2 border-slate-950 bg-amber-400 font-extrabold text-slate-950 wa-btn-neo'
              : 'border-2 border-transparent font-semibold text-slate-700 hover:border-slate-950 hover:bg-surface hover:text-slate-950',
            collapsed ? 'mx-auto w-11 justify-center px-0' : 'w-full justify-between px-3',
          ]"
          class="flex min-h-[40px] items-center rounded-none text-xs transition-colors"
        >
          <span class="flex items-center gap-2.5">
            <AppIcon :name="item.icon as any" :size="15" />
            <span v-if="!collapsed">{{ t(item.labelKey) }}</span>
          </span>
          <NavStatusIcon v-if="!collapsed && item.badge" :badge="item.badge" />
        </button>
      </div>
    </nav>

    <div class="space-y-3 border-t-2 border-slate-950 bg-slate-100 p-3 text-xs text-slate-700">
      <div
        v-if="context === 'product' && !collapsed"
        class="grid grid-cols-2 border-2 border-slate-950 bg-surface p-0.5 font-mono text-[11px] font-extrabold"
      >
        <button
          type="button"
          :disabled="switchingMode"
          @click="emit('switchProductMode', 'live')"
          :class="
            productEnvMode !== 'test'
              ? 'bg-slate-950 text-white'
              : 'text-slate-600 hover:text-slate-950'
          "
          class="inline-flex min-h-[30px] items-center justify-center gap-1.5 uppercase transition-colors disabled:opacity-60"
        >
          <span v-if="productEnvMode !== 'test'" class="h-1.5 w-1.5 bg-emerald-400"></span>
          <span>LIVE</span>
        </button>
        <button
          type="button"
          :disabled="switchingMode"
          @click="emit('switchProductMode', 'test')"
          :class="
            productEnvMode === 'test'
              ? 'bg-amber-400 text-slate-950'
              : 'text-slate-600 hover:text-slate-950'
          "
          class="inline-flex min-h-[30px] items-center justify-center gap-1.5 uppercase transition-colors disabled:opacity-60"
        >
          <span v-if="productEnvMode === 'test'" class="h-1.5 w-1.5 bg-slate-950"></span>
          <span>TEST</span>
        </button>
      </div>
      <div v-if="!collapsed" class="space-y-1.5 border-2 border-slate-950 bg-surface p-2.5">
        <div class="flex items-center justify-between">
          <span class="font-mono text-[10px] font-bold uppercase text-slate-600">{{
            t("status.planLabel")
          }}</span>
          <span class="font-extrabold text-slate-950">{{ planLabel }}</span>
        </div>
        <div class="flex items-center justify-between">
          <span class="font-mono text-[10px] font-bold uppercase text-slate-600">{{
            t("status.activations")
          }}</span>
          <span class="font-mono font-bold tabular-nums text-slate-950"
            >{{ activations }} / {{ maxActivations ?? "∞" }}</span
          >
        </div>
        <div class="h-2 w-full overflow-hidden rounded-none border-2 border-slate-950 bg-slate-200">
          <div
            class="h-full bg-amber-400 transition-all"
            :style="{
              width: `${maxActivations ? Math.min(100, Math.round((activations / maxActivations) * 100)) : 0}%`,
            }"
          ></div>
        </div>
      </div>
      <div :class="collapsed ? 'flex flex-col items-center gap-2' : 'flex items-center gap-2'">
        <button
          v-if="context === 'product'"
          type="button"
          @click="emit('switchGlobal', 'products')"
          title="Semua Produk"
          class="inline-flex min-h-[40px] min-w-[40px] items-center justify-center rounded-none border-2 border-slate-950 bg-surface text-slate-950 wa-btn-neo hover:bg-slate-50"
        >
          <AppIcon name="arrow-left" :size="15" />
        </button>
        <button
          type="button"
          @click="emit('signOut')"
          :class="collapsed ? 'w-11 px-0' : 'flex-1 px-3'"
          class="inline-flex min-h-[40px] items-center justify-center gap-2 rounded-none border-2 border-slate-950 bg-surface text-xs font-extrabold text-slate-950 wa-btn-neo hover:bg-rose-50"
        >
          <AppIcon name="logout" :size="14" />
          <span v-if="!collapsed">{{ t("nav.logout") }}</span>
        </button>
      </div>
    </div>
  </aside>
</template>
