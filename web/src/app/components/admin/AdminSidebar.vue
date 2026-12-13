<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";
import type { AdminTab } from "../../lib/dashboardNav";
import AppIcon from "../AppIcon.vue";
import BrandLogo from "../BrandLogo.vue";
export type { AdminTab };

const { t } = useI18n();

defineProps<{
  activeTab: AdminTab;
  mobileOpen: boolean;
  collapsed: boolean;
  sandboxMode: boolean;
  pendingCount: number;
}>();

const emit = defineEmits<{
  toggleCollapse: [];
  selectTab: [tab: AdminTab];
  signOut: [];
}>();

const navItems: { id: AdminTab; labelKey: string; icon: string }[] = [
  { id: "payouts", labelKey: "admin.tabPayouts", icon: "landmark" },
  { id: "managed_payments", labelKey: "admin.tabManagedPayments", icon: "zap" },
  { id: "transactions", labelKey: "admin.tabTransactions", icon: "receipt" },
  { id: "products", labelKey: "admin.tabProducts", icon: "layers" },
  { id: "builders", labelKey: "admin.tabBuilders", icon: "users" },
  { id: "webhooks", labelKey: "admin.tabWebhooks", icon: "plug" },
  { id: "coupons", labelKey: "admin.tabCoupons", icon: "tag" },
  { id: "audit", labelKey: "admin.tabAudit", icon: "terminal" },
  { id: "settings", labelKey: "admin.tabSettings", icon: "settings" },
];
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
      <a
        href="/dashboard/products"
        class="flex items-center justify-center transition-opacity hover:opacity-85"
      >
        <BrandLogo :size="26" :showWordmark="!collapsed" />
      </a>
      <button
        type="button"
        @click="emit('toggleCollapse')"
        :aria-label="collapsed ? 'Perluas sidebar' : 'Ciutkan sidebar'"
        :class="collapsed ? 'h-9 w-11' : 'min-h-[36px] min-w-[36px]'"
        class="hidden items-center justify-center rounded-none bg-transparent text-slate-700 transition hover:bg-slate-100 hover:text-slate-950 lg:inline-flex"
      >
        <AppIcon :name="collapsed ? 'chevron-right' : 'chevron-left'" :size="15" />
      </button>
    </div>

    <nav
      aria-label="Navigasi Admin"
      :class="collapsed ? 'px-2 py-3' : 'p-3'"
      class="flex-1 space-y-1.5 overflow-y-auto"
    >
      <div
        v-if="!collapsed"
        class="px-2.5 py-1.5 font-mono text-[10px] font-bold uppercase tracking-widest text-slate-600"
      >
        {{ t("status.adminBadge") }}
      </div>
      <button
        v-for="item in navItems"
        :key="item.id"
        type="button"
        @click="emit('selectTab', item.id)"
        :title="collapsed ? t(item.labelKey) : ''"
        :aria-current="activeTab === item.id ? 'page' : undefined"
        :class="[
          activeTab === item.id
            ? 'border-2 border-slate-950 bg-amber-400 font-extrabold text-slate-950 wa-btn-neo'
            : 'border-2 border-transparent font-semibold text-slate-700 hover:border-slate-950 hover:bg-surface hover:text-slate-950',
          collapsed ? 'mx-auto w-11 justify-center px-0' : 'w-full justify-between px-3',
        ]"
        class="flex min-h-[44px] items-center rounded-none text-xs transition-colors"
      >
        <span class="flex items-center gap-2.5">
          <AppIcon :name="item.icon as any" :size="16" />
          <span v-if="!collapsed">{{ t(item.labelKey) }}</span>
        </span>
        <span
          v-if="!collapsed && item.id === 'payouts' && pendingCount > 0"
          class="font-mono text-[11px] font-bold tabular-nums text-slate-700"
        >
          {{ pendingCount }}
        </span>
      </button>
    </nav>

    <div class="space-y-3 border-t-2 border-slate-950 bg-slate-100 p-3 text-xs text-slate-700">
      <div v-if="!collapsed" class="space-y-1.5 border-2 border-slate-950 bg-surface p-2.5">
        <div class="flex items-center justify-between">
          <span class="font-mono text-[10px] font-bold uppercase text-slate-600">Role</span>
          <span class="font-extrabold text-slate-950">Super Admin</span>
        </div>
        <div class="flex items-center justify-between">
          <span class="font-mono text-[10px] font-bold uppercase text-slate-600">Mode</span>
          <span class="font-mono font-bold text-slate-950">
            {{ sandboxMode ? t("status.sandbox") : t("status.live") }}
          </span>
        </div>
      </div>

      <div :class="collapsed ? 'flex flex-col items-center gap-2' : 'flex items-center gap-2'">
        <a
          href="/dashboard/products"
          :title="t('admin.backToDashboard')"
          :aria-label="t('admin.backToDashboard')"
          class="inline-flex min-h-[40px] min-w-[40px] items-center justify-center rounded-none border-2 border-slate-950 bg-surface text-slate-950 wa-btn-neo transition hover:bg-slate-50"
        >
          <AppIcon name="arrow-left" :size="15" />
        </a>
        <button
          type="button"
          @click="emit('signOut')"
          :class="collapsed ? 'w-11 px-0' : 'flex-1 px-3'"
          class="inline-flex min-h-[40px] items-center justify-center gap-2 rounded-none border-2 border-slate-950 bg-surface text-xs font-extrabold text-slate-950 wa-btn-neo transition hover:bg-rose-50"
        >
          <AppIcon name="logout" :size="14" />
          <span v-if="!collapsed">{{ t("nav.logout") }}</span>
        </button>
      </div>
    </div>
  </aside>
</template>
