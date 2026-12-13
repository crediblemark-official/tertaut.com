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
  compact?: boolean;
}>();

const emit = defineEmits<{
  select: [id: string];
}>();
</script>

<template>
  <div
    :class="
      inline
        ? 'flex h-full shrink-0 snap-x snap-mandatory items-stretch overflow-x-auto bg-slate-100'
        : 'flex snap-x snap-mandatory items-stretch overflow-x-auto border-b-2 border-slate-950 bg-slate-100'
    "
  >
    <button
      v-for="sub in tabs"
      :key="sub.id"
      type="button"
      :aria-current="activeId === sub.id ? 'page' : undefined"
      :class="[
        activeId === sub.id
          ? 'border-b-2 border-b-amber-500 bg-surface font-extrabold text-slate-950'
          : 'border-b-2 border-b-transparent font-semibold text-slate-600 hover:bg-surface/60 hover:text-slate-950',
        compact ? 'gap-1 px-2.5 text-[11px]' : 'gap-1.5 px-4 text-xs',
      ]"
      class="inline-flex min-h-[42px] shrink-0 snap-start items-center border-r border-slate-300 py-2.5 whitespace-nowrap transition"
      @click="emit('select', sub.id)"
    >
      <AppIcon v-if="sub.icon" :name="sub.icon as AppIconName" :size="13" />
      <span>{{ sub.labelKey ? t(sub.labelKey) : sub.label }}</span>
      <NavStatusIcon v-if="sub.badge" :badge="sub.badge" />
    </button>
  </div>
</template>
