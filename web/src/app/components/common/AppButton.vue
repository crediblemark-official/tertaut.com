<script setup lang="ts">
import { computed } from "vue";

const props = withDefaults(
  defineProps<{
    variant?: "primary" | "accent" | "secondary" | "ghost" | "danger";
    size?: "sm" | "md" | "lg";
    type?: "button" | "submit" | "reset";
    disabled?: boolean;
    loading?: boolean;
    block?: boolean;
  }>(),
  {
    variant: "primary",
    size: "md",
    type: "button",
    disabled: false,
    loading: false,
    block: false,
  }
);

const variantClasses = computed(() => {
  switch (props.variant) {
    case "accent":
      return "border-2 border-slate-950 bg-amber-400 text-slate-950 wa-btn-neo hover:bg-amber-300";
    case "secondary":
      return "border-2 border-slate-950 bg-surface text-slate-950 wa-btn-neo hover:bg-slate-50";
    case "ghost":
      return "bg-transparent text-slate-700 hover:bg-slate-100 hover:text-slate-950 active:scale-[0.98]";
    case "danger":
      return "border-2 border-rose-700 bg-rose-50 text-rose-700 wa-btn-neo-danger hover:bg-rose-100";
    case "primary":
    default:
      return "border-2 border-slate-950 bg-slate-950 text-white wa-btn-neo-dark hover:bg-slate-900";
  }
});

const sizeClasses = computed(() => {
  switch (props.size) {
    case "sm":
      return "min-h-[44px] sm:min-h-[36px] px-3 text-xs";
    case "lg":
      return "min-h-[48px] px-5 text-sm";
    case "md":
    default:
      return "min-h-[44px] px-4 text-sm";
  }
});
</script>

<template>
  <button
    :type="type"
    :disabled="disabled || loading"
    :aria-busy="loading || undefined"
    :class="[
      'inline-flex items-center justify-center gap-2 rounded-none font-bold transition-all duration-100 disabled:cursor-not-allowed disabled:opacity-50',
      variantClasses,
      sizeClasses,
      block ? 'w-full' : '',
    ]"
  >
    <span
      v-if="loading"
      class="h-3.5 w-3.5 animate-spin rounded-full border-2 border-current border-t-transparent"
      aria-hidden="true"
    ></span>
    <slot />
  </button>
</template>
