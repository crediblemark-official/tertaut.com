<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import AppIcon from "../../AppIcon.vue";
import NavStatusIcon from "./NavStatusIcon.vue";

const { t } = useI18n();
type AppIconName = InstanceType<typeof AppIcon>["$props"]["name"];

defineProps<{
  tabs: ReadonlyArray<{
    id: string;
    label: string;
    labelKey?: string;
    icon?: string;
    badge?: string | number;
  }>;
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
        ? 'flex shrink-0 snap-x snap-mandatory items-center gap-2 overflow-x-auto px-4 py-2 lg:px-6'
        : 'flex snap-x snap-mandatory items-center gap-2 overflow-x-auto border-b-2 border-slate-950 bg-slate-100 px-4 py-2 lg:px-6'
    "
  >
    <button
      v-for="sub in tabs"
      :key="sub.id"
      type="button"
      :aria-current="activeId === sub.id ? 'page' : undefined"
      :class="
        activeId === sub.id
          ? 'border-2 border-slate-950 bg-amber-400 font-extrabold text-slate-950 wa-btn-neo'
          : 'border-2 border-transparent font-semibold text-slate-700 hover:border-slate-950 hover:bg-surface hover:text-slate-950'
      "
      class="inline-flex min-h-[38px] shrink-0 snap-start items-center gap-1.5 px-3 text-xs transition sm:min-h-[34px]"
      @click="emit('select', sub.id)"
    >
      <AppIcon v-if="sub.icon" :name="sub.icon as AppIconName" :size="13" />
      <span>{{ sub.labelKey ? t(sub.labelKey) : sub.label }}</span>
      <NavStatusIcon v-if="sub.badge" :badge="sub.badge" />
    </button>
  </div>
</template>
