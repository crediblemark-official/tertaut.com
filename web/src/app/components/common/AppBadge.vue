<script setup lang="ts">
import { computed } from "vue";

const props = withDefaults(
  defineProps<{
    tone?: "neutral" | "success" | "warning" | "danger" | "info" | "studio";
    variant?: "seal" | "signal";
    pill?: boolean;
  }>(),
  {
    tone: "neutral",
    variant: "seal",
    pill: false,
  }
);

const sealClasses = computed(() => {
  switch (props.tone) {
    case "success":
      return "border-l-emerald-600 bg-emerald-50 text-emerald-800";
    case "warning":
      return "border-l-slate-950 bg-amber-400 text-slate-950";
    case "danger":
      return "border-l-rose-600 bg-rose-50 text-rose-800";
    case "info":
      return "border-l-sky-600 bg-sky-50 text-sky-800";
    case "studio":
      return "border-l-indigo-600 bg-indigo-50 text-indigo-800";
    case "neutral":
    default:
      return "border-l-slate-950 bg-slate-100 text-slate-800";
  }
});

const signalClasses = computed(() => {
  switch (props.tone) {
    case "success":
      return { dot: "bg-emerald-600", text: "text-emerald-800" };
    case "warning":
      return { dot: "bg-amber-500", text: "text-slate-950" };
    case "danger":
      return { dot: "bg-rose-600", text: "text-rose-800" };
    case "info":
      return { dot: "bg-sky-600", text: "text-sky-800" };
    case "studio":
      return { dot: "bg-indigo-600", text: "text-indigo-800" };
    case "neutral":
    default:
      return { dot: "bg-slate-600", text: "text-slate-800" };
  }
});
</script>

<template>
  <span
    v-if="variant === 'signal'"
    :class="[
      'inline-flex items-center gap-1.5 font-mono text-[10px] font-bold lowercase tracking-wider',
      signalClasses.text,
    ]"
  >
    <span :class="['h-1.5 w-1.5 shrink-0', signalClasses.dot]" aria-hidden="true" />
    <slot />
  </span>
  <span
    v-else
    :class="[
      'inline-flex items-center border-l-2 pl-1.5 pr-2 py-px font-mono text-[9px] font-bold lowercase leading-tight tracking-wider',
      pill ? 'rounded-full border border-l-2' : 'wa-badge-cut',
      sealClasses,
    ]"
  >
    <slot />
  </span>
</template>
