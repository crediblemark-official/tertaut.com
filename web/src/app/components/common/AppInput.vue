<script setup lang="ts">
import { computed } from "vue";

const props = withDefaults(
  defineProps<{
    modelValue: string | number;
    id?: string;
    label?: string;
    type?: string;
    placeholder?: string;
    error?: string;
    hint?: string;
    mono?: boolean;
    required?: boolean;
    disabled?: boolean;
    autocomplete?: string;
  }>(),
  {
    type: "text",
    mono: false,
    required: false,
    disabled: false,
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
    <input
      :id="id"
      :type="type"
      :value="modelValue"
      :placeholder="placeholder"
      :required="required"
      :disabled="disabled"
      :autocomplete="autocomplete"
      :aria-invalid="Boolean(error) || undefined"
      :aria-describedby="describedBy"
      @input="emit('update:modelValue', ($event.target as HTMLInputElement).value)"
      :class="[
        'min-h-[44px] w-full rounded-none border-[1.5px] bg-surface px-3 py-2 text-sm text-slate-950 placeholder:text-slate-400 transition-colors focus:bg-amber-50/40 focus:outline-none focus-visible:outline-2 focus-visible:outline-offset-0 disabled:cursor-not-allowed disabled:bg-slate-100',
        mono ? 'font-mono text-xs tracking-wide' : '',
        error
          ? 'border-rose-600 focus-visible:outline-rose-600'
          : 'border-slate-950 focus-visible:outline-amber-600',
      ]"
    />
    <p v-if="error" :id="id ? `${id}-error` : undefined" class="text-xs font-medium text-rose-700">
      {{ error }}
    </p>
    <p v-else-if="hint" :id="id ? `${id}-hint` : undefined" class="text-xs text-slate-600">
      {{ hint }}
    </p>
  </div>
</template>
