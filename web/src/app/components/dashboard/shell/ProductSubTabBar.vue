<script setup lang="ts">
import AppBadge from "../../common/AppBadge.vue";

defineProps<{
  tabs: ReadonlyArray<{ id: string; label: string; badge?: string | number }>;
  activeId: string;
  badgeTone?: "warning" | "studio";
  inline?: boolean;
}>();

const emit = defineEmits<{
  select: [id: string];
}>();
</script>

<template>
  <div
    :class="
      inline
        ? 'flex shrink-0 snap-x snap-mandatory items-stretch gap-1 overflow-x-auto'
        : 'flex snap-x snap-mandatory items-stretch gap-1 overflow-x-auto border-b border-slate-950 bg-slate-50 px-4 lg:px-6'
    "
  >
    <button
      v-for="sub in tabs"
      :key="sub.id"
      type="button"
      :aria-current="activeId === sub.id ? 'page' : undefined"
      :class="
        activeId === sub.id
          ? 'border-slate-950 bg-surface font-extrabold text-slate-950'
          : 'border-transparent text-slate-600 hover:text-slate-950'
      "
      class="inline-flex min-h-[44px] shrink-0 snap-start items-center gap-2 border-b-[3px] px-3.5 text-xs transition-colors"
      @click="emit('select', sub.id)"
    >
      <span>{{ sub.label }}</span>
      <AppBadge v-if="sub.badge" :tone="badgeTone || 'warning'">{{ sub.badge }}</AppBadge>
    </button>
  </div>
</template>
