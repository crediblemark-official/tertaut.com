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
      return "border-slate-950 bg-emerald-300 text-slate-950";
    case "warning":
      return "border-slate-950 bg-amber-400 text-slate-950";
    case "danger":
      return "border-slate-950 bg-rose-300 text-slate-950";
    case "info":
      return "border-slate-950 bg-sky-200 text-slate-950";
    case "studio":
      return "border-slate-950 bg-indigo-200 text-slate-950";
    case "neutral":
    default:
      return "border-slate-950 bg-slate-100 text-slate-900";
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
      'inline-flex items-center border-2 px-2 py-0.5 font-mono text-[10px] font-extrabold uppercase leading-tight tracking-wider',
      pill ? 'rounded-full' : 'rounded-none',
      sealClasses,
    ]"
  >
    <slot />
  </span>
</template>
