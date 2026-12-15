<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import AppButton from "../../common/AppButton.vue";

const { t } = useI18n();

defineProps<{
  isTestProduct: boolean;
  createdApiKeyReveal: { appId: string; name: string; apiKey: string } | null;
  loadError: string | null;
}>();

const emit = defineEmits<{
  copyApiKey: [];
  dismissApiKey: [];
}>();
</script>

<template>
  <div
    v-if="isTestProduct"
    class="flex items-center justify-between gap-2 bg-amber-300 px-4 py-1.5 font-mono text-xs font-extrabold text-slate-950 lg:px-6"
  >
    <span class="flex items-center gap-2">
      <span class="h-2 w-2 bg-slate-950"></span>
      <span>{{ t("shell.testActive") }}</span>
    </span>
    <span class="hidden uppercase sm:inline">TEST</span>
  </div>

  <div
    v-if="createdApiKeyReveal"
    class="border-b border-amber-200 bg-amber-50 px-4 py-4 text-xs lg:px-6"
  >
    <div class="flex flex-wrap items-start justify-between gap-3">
      <div>
        <p class="font-bold text-slate-950">
          {{ t("shell.saveApiKey", { name: createdApiKeyReveal.name }) }}
        </p>
        <p class="mt-1 font-mono font-semibold text-slate-900">
          {{ createdApiKeyReveal.apiKey }}
        </p>
      </div>
      <div class="flex items-center gap-2">
        <AppButton variant="accent" size="sm" @click="emit('copyApiKey')">{{
          t("shell.copy")
        }}</AppButton>
        <AppButton variant="secondary" size="sm" @click="emit('dismissApiKey')">{{
          t("shell.close")
        }}</AppButton>
      </div>
    </div>
  </div>

  <div
    v-if="loadError"
    role="alert"
    aria-live="polite"
    class="border-b border-rose-200 bg-rose-50 px-4 py-3 text-xs font-medium text-rose-700 lg:px-6"
  >
    {{ loadError }}
  </div>
</template>
