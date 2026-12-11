<script setup lang="ts">
import AppIcon from "../AppIcon.vue";

type AppIconName = InstanceType<typeof AppIcon>["$props"]["name"];

export interface TelemetryCell {
  id: string;
  idx: string;
  label: string;
  icon?: AppIconName;
  value: string;
  valueClass?: string;
  sub?: string;
  subClass?: string;
  clickable?: boolean;
}

defineProps<{
  items: ReadonlyArray<TelemetryCell>;
  bordered?: boolean;
  cols?: 3 | 4;
}>();

const emit = defineEmits<{
  select: [id: string];
}>();
</script>

<template>
  <div
    :class="[
      bordered ? 'border-b-2 border-slate-950' : '',
      cols === 3 ? 'sm:grid sm:grid-cols-3' : 'sm:grid sm:grid-cols-2 lg:grid-cols-4',
    ]"
    class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto bg-slate-100/80 p-4 sm:overflow-visible lg:p-6"
  >
    <component
      :is="item.clickable ? 'button' : 'div'"
      v-for="item in items"
      :key="item.id"
      :type="item.clickable ? 'button' : undefined"
      :class="
        item.clickable
          ? 'bg-amber-300 text-left transition hover:-translate-y-0.5 hover:bg-amber-200'
          : 'bg-surface'
      "
      class="flex min-w-[74%] shrink-0 snap-start flex-col justify-between border-2 border-slate-950 p-4 wa-cta-offset sm:min-w-0"
      @click="item.clickable && emit('select', item.id)"
    >
      <div class="flex items-center justify-between gap-2">
        <span
          class="inline-flex items-center gap-1.5 font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700"
        >
          <AppIcon v-if="item.icon" :name="item.icon" :size="12" class="text-slate-700" />
          <span class="truncate">{{ item.label }}</span>
        </span>
        <span class="font-mono text-[10px] font-extrabold tabular-nums text-slate-500">
          {{ item.idx }}
        </span>
      </div>
      <div
        :class="[
          'mt-2.5 truncate font-mono text-2xl font-extrabold tabular-nums sm:text-3xl',
          item.valueClass || 'text-slate-950',
        ]"
      >
        {{ item.value }}
      </div>
      <div class="mt-2.5 h-[3px] w-7 bg-amber-500" aria-hidden="true" />
      <div
        v-if="item.sub"
        :class="['mt-2 truncate font-mono text-[11px]', item.subClass || 'text-slate-600']"
      >
        {{ item.sub }}
      </div>
    </component>
  </div>
</template>
