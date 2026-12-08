<script setup lang="ts">
import type { GlobalTab, NavItem } from "../../../lib/dashboardNav";
import AppIcon from "../../AppIcon.vue";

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
    class="fixed inset-x-0 bottom-0 z-30 border-t border-slate-200 bg-surface/95 pb-[env(safe-area-inset-bottom)] backdrop-blur-md lg:hidden"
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
        <span class="truncate">{{ item.label.split(" ")[0] }}</span>
      </button>
    </div>
  </nav>
</template>
