<script setup lang="ts">
import { computed } from "vue";

const props = withDefaults(
  defineProps<{
    tone?: "neutral" | "success" | "warning" | "danger" | "info" | "studio";
    pill?: boolean;
  }>(),
  {
    tone: "neutral",
    pill: false,
  }
);

const toneClasses = computed(() => {
  switch (props.tone) {
    case "success":
      return "border-emerald-700 bg-emerald-50 text-emerald-800";
    case "warning":
      return "border-slate-950 bg-amber-400 text-slate-950";
    case "danger":
      return "border-rose-700 bg-rose-50 text-rose-800";
    case "info":
      return "border-sky-700 bg-sky-50 text-sky-800";
    case "studio":
      return "border-indigo-700 bg-indigo-50 text-indigo-800";
    case "neutral":
    default:
      return "border-slate-950 bg-slate-100 text-slate-800";
  }
});
</script>

<template>
  <span
    :class="[
      'inline-flex items-center border px-2 py-0.5 font-mono text-[10px] font-bold uppercase tracking-wider',
      pill ? 'rounded-full' : 'rounded-none',
      toneClasses,
    ]"
  >
    <slot />
  </span>
</template>
