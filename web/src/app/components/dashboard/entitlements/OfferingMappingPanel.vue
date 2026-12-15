<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import AppBadge from "../../common/AppBadge.vue";

const { t } = useI18n();
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import AppSelect from "../../common/AppSelect.vue";

defineProps<{
  prices: any[];
  entitlements: any[];
  mappings: any[];
  selectedPriceId: string;
  mapEntitlementId: string;
  mapQuota: string;
  mapAutoLicense: boolean;
  mappingBusy: boolean;
}>();

const emit = defineEmits<{
  "update:selectedPriceId": [v: string];
  "update:mapEntitlementId": [v: string];
  "update:mapQuota": [v: string];
  "update:mapAutoLicense": [v: boolean];
  attach: [];
  remove: [entitlementId: string];
}>();
</script>

<template>
  <div class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-6">
    <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700">
      {{ t("offeringMap.step2") }}
    </h3>
    <div
      v-if="prices.length === 0"
      class="border-2 border-slate-950 bg-amber-300 p-4 text-xs font-semibold text-slate-950"
    >
      {{ t("offeringMap.noPrices") }}
    </div>
    <template v-else>
      <AppSelect
        id="map-price"
        :modelValue="selectedPriceId"
        @update:modelValue="(v) => emit('update:selectedPriceId', v)"
        :label="t('offeringMap.selectPlan')"
      >
        <option v-for="p in prices" :key="p.id" :value="p.id">
          {{ p.name }} ({{ p.pricingModel }})
        </option>
      </AppSelect>

      <form
        v-if="entitlements.length > 0"
        @submit.prevent="emit('attach')"
        class="space-y-3 border-2 border-slate-950 bg-slate-50 p-3.5"
      >
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <AppSelect
            id="map-entitlement"
            :modelValue="mapEntitlementId"
            @update:modelValue="(v) => emit('update:mapEntitlementId', v)"
            label="Entitlement"
          >
            <option v-for="e in entitlements" :key="e.id" :value="e.id">
              {{ e.key }} ({{ e.name }})
            </option>
          </AppSelect>
          <AppInput
            id="map-quota"
            :modelValue="mapQuota"
            @update:modelValue="(v) => emit('update:mapQuota', String(v))"
            type="number"
            :label="t('offeringMap.quotaLabel')"
            placeholder="100000"
            mono
          />
        </div>
        <label class="flex items-center gap-2 text-xs text-slate-700">
          <input
            :checked="mapAutoLicense"
            @change="emit('update:mapAutoLicense', ($event.target as HTMLInputElement).checked)"
            type="checkbox"
            class="rounded border-slate-300"
          />
          {{ t("offeringMap.autoIssue") }}
        </label>
        <AppButton type="submit" variant="secondary" size="sm" :loading="mappingBusy">
          {{ t("offeringMap.saveBtn") }}
        </AppButton>
      </form>

      <div class="divide-y divide-slate-200 border-2 border-slate-950">
        <div v-if="mappings.length === 0" class="p-4 text-xs text-slate-500">
          {{ t("offeringMap.empty") }}
        </div>
        <div
          v-for="m in mappings"
          :key="m.id"
          class="flex items-center justify-between px-3.5 py-2.5 text-xs"
        >
          <div class="flex flex-wrap items-center gap-2">
            <span class="font-mono font-bold text-slate-950">{{ m.entitlementKey }}</span>
            <AppBadge v-if="m.quotaAmount" tone="warning">{{
              t("offeringMap.quotaBadge", { amount: m.quotaAmount })
            }}</AppBadge>
            <AppBadge v-if="m.autoIssueLicense" tone="neutral">Auto-Key</AppBadge>
          </div>
          <button
            type="button"
            @click="emit('remove', m.entitlementId)"
            class="text-[11px] font-semibold text-rose-600 hover:underline"
          >
            {{ t("offeringMap.unlinkBtn") }}
          </button>
        </div>
      </div>
    </template>
  </div>
</template>
