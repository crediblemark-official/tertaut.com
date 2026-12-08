<script setup lang="ts">
import AppBadge from "../../common/AppBadge.vue";
import AppIcon from "../../AppIcon.vue";

type AppIconName = InstanceType<typeof AppIcon>["$props"]["name"];

defineProps<{
  tabs: ReadonlyArray<{ id: string; label: string; icon?: string; badge?: string | number }>;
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
        ? 'flex shrink-0 snap-x snap-mandatory items-stretch gap-3 overflow-x-auto px-4 lg:px-6'
        : 'flex snap-x snap-mandatory items-stretch gap-3 overflow-x-auto border-b border-slate-950 bg-slate-50 px-4 lg:px-6'
    "
  >
    <button
      v-for="sub in tabs"
      :key="sub.id"
      type="button"
      :aria-current="activeId === sub.id ? 'page' : undefined"
      :class="
        activeId === sub.id
          ? 'font-extrabold text-slate-950 underline decoration-amber-500 decoration-2 underline-offset-4'
          : 'font-medium text-slate-600 hover:text-slate-950'
      "
      class="inline-flex min-h-[44px] shrink-0 snap-start items-center gap-1.5 px-1.5 text-xs transition-colors"
      @click="emit('select', sub.id)"
    >
      <AppIcon v-if="sub.icon" :name="sub.icon as AppIconName" :size="13" />
      <span>{{ sub.label }}</span>
      <AppBadge v-if="sub.badge" :tone="badgeTone || 'warning'">{{ sub.badge }}</AppBadge>
    </button>
  </div>
</template>
