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
    <div
      class="mx-auto grid h-14 max-w-lg items-center"
      :style="{ gridTemplateColumns: `repeat(${Math.max(1, items.length)}, minmax(0, 1fr))` }"
    >
      <button
        v-for="item in items"
        :key="item.id"
        type="button"
        @click="emit('select', item.id)"
        :aria-current="context === 'global' && activeTab === item.id ? 'page' : undefined"
        :class="
          context === 'global' && activeTab === item.id
            ? 'text-amber-700 font-bold'
            : 'text-slate-600'
        "
        class="flex min-h-[44px] min-w-0 flex-col items-center justify-center gap-0.5 px-1 text-[10px] transition-colors"
      >
        <AppIcon :name="item.icon as any" :size="16" />
        <span class="max-w-full truncate">{{
          (item.labelKey ? t(item.labelKey) : item.label).split(" ")[0]
        }}</span>
      </button>
    </div>
  </nav>
</template>
