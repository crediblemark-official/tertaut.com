<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import type { GlobalTab, NavItem } from "../../../lib/dashboardNav";
import AppIcon from "../../AppIcon.vue";

const { t } = useI18n();

defineProps<{
  items: NavItem<GlobalTab>[];
  activeTab: GlobalTab;
  context: "global" | "product";
}>();

const emit = defineEmits<{
  select: [tab: GlobalTab];
}>();
</script>

<template>
  <nav
    aria-label="Navigasi Cepat Bawah"
    class="fixed inset-x-0 bottom-0 z-30 border-t-2 border-slate-950 bg-surface pb-[env(safe-area-inset-bottom)] lg:hidden"
  >
    <div class="mx-auto grid h-14 max-w-lg grid-cols-4 items-center">
      <button
        v-for="item in items"
        :key="item.id"
        type="button"
        @click="emit('select', item.id)"
        :aria-current="context === 'global' && activeTab === item.id ? 'page' : undefined"
        :class="
          context === 'global' && activeTab === item.id
            ? 'text-amber-700 font-semibold'
            : 'text-slate-600'
        "
        class="flex min-h-[44px] flex-col items-center justify-center gap-0.5 text-[11px] transition-colors"
      >
        <AppIcon :name="item.icon as any" :size="17" />
        <span class="truncate">{{
          (item.labelKey ? t(item.labelKey) : item.label).split(" ")[0]
        }}</span>
      </button>
    </div>
  </nav>
</template>
