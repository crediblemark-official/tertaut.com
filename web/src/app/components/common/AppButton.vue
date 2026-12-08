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
      return "bg-amber-500 text-slate-950 border-2 border-slate-950 wa-cta-offset hover:bg-amber-400 active:translate-x-[2px] active:translate-y-[2px] active:shadow-none";
    case "secondary":
      return "bg-surface text-slate-950 border-[1.5px] border-slate-950 hover:bg-slate-100 active:translate-x-[1px] active:translate-y-[1px]";
    case "ghost":
      return "bg-transparent text-slate-700 border-[1.5px] border-transparent hover:bg-slate-100 hover:border-slate-300 hover:text-slate-950";
    case "danger":
      return "bg-surface text-rose-700 border-[1.5px] border-slate-950 hover:bg-rose-50 active:translate-x-[1px] active:translate-y-[1px]";
    case "primary":
    default:
      return "bg-slate-950 text-white border-2 border-slate-950 wa-cta-dark-offset hover:bg-slate-800 active:translate-x-[2px] active:translate-y-[2px] active:shadow-none";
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
