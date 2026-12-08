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
  sub: string;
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
      bordered ? 'border-y border-slate-200' : '',
      cols === 3 ? 'lg:grid-cols-3' : 'lg:grid-cols-4',
    ]"
    class="flex snap-x snap-mandatory overflow-x-auto divide-x divide-slate-200 lg:grid lg:overflow-visible"
  >
    <component
      :is="item.clickable ? 'button' : 'div'"
      v-for="item in items"
      :key="item.id"
      :type="item.clickable ? 'button' : undefined"
      :class="
        item.clickable
          ? 'min-w-[60%] text-left transition-colors hover:bg-amber-50/40'
          : 'min-w-[56%]'
      "
      class="shrink-0 snap-start p-4 sm:min-w-[40%] lg:min-w-0 lg:p-5"
      @click="item.clickable && emit('select', item.id)"
    >
      <div class="flex items-center justify-between gap-2">
        <span
          class="inline-flex items-center gap-1.5 font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600"
        >
          <AppIcon v-if="item.icon" :name="item.icon" :size="12" class="text-slate-500" />
          <span>{{ item.label }}</span>
        </span>
        <span class="font-mono text-[10px] font-bold tabular-nums text-slate-400">
          {{ item.idx }}
        </span>
      </div>
      <div
        :class="[
          'mt-2 truncate font-mono text-2xl font-extrabold tabular-nums',
          item.valueClass || 'text-slate-950',
        ]"
      >
        {{ item.value }}
      </div>
      <div class="mt-2.5 h-[2px] w-6 bg-amber-500" aria-hidden="true" />
      <div :class="['mt-2 truncate font-mono text-[11px]', item.subClass || 'text-slate-600']">
        {{ item.sub }}
      </div>
    </component>
  </div>
</template>
