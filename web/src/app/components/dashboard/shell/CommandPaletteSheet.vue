<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import AppIcon from "../../AppIcon.vue";
import BottomSheet from "../../common/BottomSheet.vue";

const { t } = useI18n();

defineProps<{
  open: boolean;
  query: string;
  activeIdx: number;
  items: { label: string; sub: string; action: () => void }[];
}>();

const emit = defineEmits<{
  close: [];
  "update:query": [value: string];
  select: [action: () => void];
}>();
</script>

<template>
  <BottomSheet :open="open" @close="emit('close')">
    <div class="flex items-center gap-2 border-b border-slate-200 px-4 py-3">
      <AppIcon name="search" :size="16" class="shrink-0 text-slate-500" />
      <input
        :value="query"
        autofocus
        type="text"
        :placeholder="t('shell.searchPlaceholder')"
        @input="emit('update:query', ($event.target as HTMLInputElement).value)"
        class="min-h-[36px] flex-1 bg-transparent text-sm text-slate-950 placeholder:text-slate-400 focus:outline-none"
      />
      <button
        type="button"
        @click="emit('close')"
        :aria-label="t('shell.closePalette')"
        class="rounded border border-slate-200 bg-slate-100 px-2 py-0.5 font-mono text-[10px] font-bold text-slate-700"
      >
        ESC
      </button>
    </div>
    <div class="max-h-72 divide-y divide-slate-200 overflow-y-auto text-xs">
      <div v-if="items.length === 0" class="px-4 py-6 text-center text-slate-600">
        {{ t("shell.noResults") }}
      </div>
      <button
        v-for="(item, idx) in items"
        :key="idx"
        type="button"
        @click="emit('select', item.action)"
        :class="idx === activeIdx ? 'bg-amber-50' : 'hover:bg-slate-50'"
        class="flex min-h-[44px] w-full items-center justify-between px-4 py-2.5 text-left transition-colors"
      >
        <span class="font-semibold text-slate-950">{{ item.label }}</span>
        <span class="font-mono text-[11px] text-slate-600">{{ item.sub }}</span>
      </button>
    </div>
  </BottomSheet>
</template>
