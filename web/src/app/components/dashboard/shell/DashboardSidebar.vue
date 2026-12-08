<script setup lang="ts">
import type { GlobalTab, NavItem, WsTab } from "../../../lib/dashboardNav";
import AppIcon from "../../AppIcon.vue";
import BrandLogo from "../../BrandLogo.vue";
import AppBadge from "../../common/AppBadge.vue";

defineProps<{
  context: "global" | "product";
  activeGlobalTab: GlobalTab;
  activeWsTab: WsTab;
  globalNavItems: NavItem<GlobalTab>[];
  wsNavItems: NavItem<WsTab>[];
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
  newProduct: [];
  signOut: [];
}>();
</script>

<template>
  <aside
    :class="[mobileOpen ? 'flex' : 'hidden lg:flex', collapsed ? 'lg:w-20' : 'lg:w-64']"
    class="fixed left-0 top-14 z-40 h-[calc(100vh-3.5rem)] w-64 shrink-0 flex-col border-r-2 border-slate-950 bg-slate-50 transition-[width] duration-150 lg:sticky lg:top-0 lg:h-screen"
  >
    <!-- Brand + Collapse -->
    <div
      :class="collapsed ? 'flex-col gap-2.5 px-2 py-3' : 'h-14 justify-between px-4'"
      class="flex shrink-0 items-center border-b-2 border-slate-950 bg-surface"
    >
      <button
        type="button"
        @click="emit('switchGlobal', 'products')"
        :title="collapsed ? 'Tertaut — Beranda Produk' : ''"
        class="flex items-center justify-center transition-opacity hover:opacity-85"
      >
        <BrandLogo :size="26" :showWordmark="!collapsed" />
      </button>

      <button
        type="button"
        @click="emit('toggleCollapse')"
        :aria-label="collapsed ? 'Perluas sidebar' : 'Ciutkan sidebar'"
        :title="collapsed ? 'Perluas sidebar' : 'Ciutkan sidebar'"
        :class="collapsed ? 'h-9 w-11' : 'min-h-[36px] min-w-[36px]'"
        class="hidden items-center justify-center rounded-none border-[1.5px] border-slate-950 bg-surface text-slate-900 transition hover:bg-slate-100 lg:inline-flex"
      >
        <AppIcon :name="collapsed ? 'chevron-right' : 'chevron-left'" :size="15" />
      </button>
    </div>

    <!-- Global Nav -->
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
        Workspace Akun
      </div>
      <button
        v-for="item in globalNavItems"
        :key="item.id"
        type="button"
        @click="emit('switchGlobal', item.id)"
        :title="collapsed ? item.label : ''"
        :aria-current="activeGlobalTab === item.id ? 'page' : undefined"
        :class="[
          activeGlobalTab === item.id
            ? collapsed
              ? 'border-slate-950 bg-amber-400 font-bold text-slate-950'
              : 'border-slate-950 border-l-4 border-l-amber-500 bg-surface font-bold text-slate-950'
            : 'border-transparent text-slate-700 hover:bg-slate-200/60 hover:text-slate-950',
          collapsed ? 'mx-auto w-11 justify-center px-0' : 'w-full justify-between px-3',
        ]"
        class="flex min-h-[44px] items-center rounded-none border-[1.5px] text-xs transition-colors"
      >
        <span class="flex items-center gap-2.5">
          <AppIcon :name="item.icon as any" :size="16" />
          <span v-if="!collapsed">{{ item.label }}</span>
        </span>
        <span
          v-if="!collapsed && item.badge !== undefined"
          class="font-mono text-[11px] font-bold tabular-nums text-slate-600"
        >
          {{ item.badge }}
        </span>
      </button>
    </nav>

    <!-- Product Nav -->
    <nav
      v-else
      aria-label="Navigasi Produk"
      :class="collapsed ? 'px-2 py-3' : 'p-3'"
      class="flex-1 space-y-1.5 overflow-y-auto"
    >
      <div
        v-if="!collapsed"
        class="truncate px-2.5 py-1.5 font-mono text-[10px] font-bold uppercase tracking-widest text-slate-600"
      >
        {{ selectedProductName }}
      </div>
      <button
        v-for="item in wsNavItems"
        :key="item.id"
        type="button"
        @click="emit('switchWs', item.id)"
        :title="collapsed ? item.label : ''"
        :aria-current="activeWsTab === item.id ? 'page' : undefined"
        :class="[
          activeWsTab === item.id
            ? collapsed
              ? 'border-slate-950 bg-amber-400 font-bold text-slate-950'
              : 'border-slate-950 border-l-4 border-l-amber-500 bg-surface font-bold text-slate-950'
            : 'border-transparent text-slate-700 hover:bg-slate-200/60 hover:text-slate-950',
          collapsed ? 'mx-auto w-11 justify-center px-0' : 'w-full justify-between px-3',
        ]"
        class="flex min-h-[44px] items-center rounded-none border-[1.5px] text-xs transition-colors"
      >
        <span class="flex items-center gap-2.5">
          <AppIcon :name="item.icon as any" :size="16" />
          <span v-if="!collapsed">{{ item.label }}</span>
        </span>
        <AppBadge v-if="!collapsed && item.badge" tone="warning">{{ item.badge }}</AppBadge>
      </button>
    </nav>

    <!-- Footer Quota & Actions -->
    <div class="space-y-3 border-t border-slate-300 bg-slate-50 p-3 text-xs text-slate-700">
      <div v-if="!collapsed" class="space-y-1.5">
        <div class="flex items-center justify-between">
          <span class="text-slate-600">Paket</span>
          <span class="font-bold text-slate-950">{{ planLabel }}</span>
        </div>
        <div class="flex items-center justify-between">
          <span class="text-slate-600">Aktivasi</span>
          <span class="font-mono font-semibold tabular-nums text-slate-950">
            {{ activations }} / {{ maxActivations ?? "∞" }}
          </span>
        </div>
        <div class="h-1.5 w-full overflow-hidden rounded-none border border-slate-950 bg-slate-200">
          <div
            class="h-full bg-amber-500 transition-all"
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
          aria-label="Semua Produk"
          class="inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-none border-[1.5px] border-slate-950 bg-surface text-slate-900 hover:bg-slate-100"
        >
          <AppIcon name="arrow-left" :size="15" />
        </button>
        <button
          type="button"
          @click="emit('signOut')"
          aria-label="Keluar dari console"
          :class="collapsed ? 'w-11 px-0' : 'flex-1 px-3'"
          class="inline-flex min-h-[44px] items-center justify-center gap-2 rounded-none border-[1.5px] border-slate-950 bg-surface text-xs font-bold text-slate-900 transition hover:bg-slate-100"
        >
          <AppIcon name="logout" :size="14" />
          <span v-if="!collapsed">Keluar</span>
        </button>
      </div>
    </div>
  </aside>
</template>
