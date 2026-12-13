<script setup lang="ts">
import AppIcon from "../AppIcon.vue";

defineProps<{
  label: string;
  value: string | number;
  hint?: string;
  highlight?: boolean;
  hintTone?: "muted" | "success" | "bold";
  icon?: InstanceType<typeof AppIcon>["$props"]["name"];
  snapMobile?: boolean;
}>();
</script>

<template>
  <article
    class="flex min-h-[124px] flex-col justify-between border-2 border-slate-950 p-4 wa-cta-offset"
    :class="[
      highlight ? 'bg-amber-300' : 'bg-surface',
      snapMobile ? 'min-w-[78%] shrink-0 snap-start sm:min-w-0' : '',
    ]"
  >
    <div class="flex items-center justify-between gap-2">
      <span
        class="font-mono text-[11px] font-extrabold uppercase tracking-wider"
        :class="highlight ? 'text-slate-950' : 'text-slate-700'"
      >
        {{ label }}
      </span>
      <span
        v-if="icon"
        class="flex h-5 w-5 shrink-0 items-center justify-center border border-slate-950 bg-slate-100 text-slate-950"
      >
        <AppIcon :name="icon" :size="12" />
      </span>
    </div>

    <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
      {{ value }}
    </div>

    <p
      class="mt-1.5 font-mono text-[11px]"
      :class="
        highlight || hintTone === 'bold'
          ? 'font-bold text-slate-900'
          : hintTone === 'success'
            ? 'font-bold text-emerald-700'
            : 'text-slate-600'
      "
    >
      {{ hint || "\u00A0" }}
    </p>
  </article>
</template>
