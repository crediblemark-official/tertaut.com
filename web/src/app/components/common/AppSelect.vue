<script setup lang="ts">
import { computed } from "vue";

const props = withDefaults(
  defineProps<{
    modelValue: string | number;
    id?: string;
    label?: string;
    error?: string;
    hint?: string;
    mono?: boolean;
    required?: boolean;
    disabled?: boolean;
    size?: "md" | "sm";
  }>(),
  {
    mono: false,
    required: false,
    disabled: false,
    size: "md",
  }
);

const emit = defineEmits<{
  "update:modelValue": [value: string];
}>();

const describedBy = computed(() => {
  if (!props.id) return undefined;
  if (props.error) return `${props.id}-error`;
  if (props.hint) return `${props.id}-hint`;
  return undefined;
});
</script>

<template>
  <div class="space-y-1.5">
    <label
      v-if="label"
      :for="id"
      class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
    >
      {{ label }}
      <span v-if="required" class="text-rose-600" aria-hidden="true">*</span>
    </label>
    <div class="relative">
      <select
        :id="id"
        :value="modelValue"
        :required="required"
        :disabled="disabled"
        :aria-invalid="Boolean(error) || undefined"
        :aria-describedby="describedBy"
        @change="emit('update:modelValue', ($event.target as HTMLSelectElement).value)"
        :class="[
          'w-full appearance-none rounded-none border-2 bg-surface pl-3 pr-9 text-slate-950 transition-colors focus:bg-amber-50/40 focus:outline-none focus-visible:outline-2 focus-visible:outline-offset-0 disabled:cursor-not-allowed disabled:bg-slate-100',
          size === 'sm' ? 'min-h-[36px] py-1.5 text-xs font-semibold' : 'min-h-[44px] py-2 text-sm',
          mono ? 'font-mono text-xs tracking-wide' : '',
          error
            ? 'border-rose-600 focus-visible:outline-rose-600'
            : 'border-slate-950 focus-visible:outline-amber-600',
        ]"
      >
        <slot />
      </select>
      <svg
        aria-hidden="true"
        viewBox="0 0 16 16"
        fill="none"
        class="pointer-events-none absolute right-2.5 top-1/2 h-4 w-4 -translate-y-1/2 text-slate-950"
      >
        <path d="M4 6l4 4 4-4" stroke="currentColor" stroke-width="2" stroke-linecap="square" />
      </svg>
    </div>
    <p v-if="error" :id="id ? `${id}-error` : undefined" class="text-xs font-medium text-rose-700">
      {{ error }}
    </p>
    <p v-else-if="hint" :id="id ? `${id}-hint` : undefined" class="text-xs text-slate-600">
      {{ hint }}
    </p>
  </div>
</template>
