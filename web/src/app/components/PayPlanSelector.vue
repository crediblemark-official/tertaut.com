<script setup lang="ts">
import { formatCurrency } from "../lib/api";
import { useI18n } from "../composables/useI18n";
import type { ProductPriceItem } from "../lib/payCheckoutTypes";

const { t } = useI18n();

defineProps<{
  prices: ProductPriceItem[];
  selectedPriceId: string;
  currency: "IDR" | "USD";
}>();

const emit = defineEmits<{
  "update:selectedPriceId": [val: string];
  "update:currency": [val: "IDR" | "USD"];
}>();
</script>

<template>
  <div v-if="prices.length" class="space-y-2">
    <div class="flex items-center justify-between">
      <span class="font-semibold text-slate-800">{{ t("pay.choosePlan") }}</span>
      <div class="inline-flex overflow-hidden border-2 border-slate-950">
        <button
          v-for="cur in ['IDR', 'USD'] as const"
          :key="cur"
          type="button"
          @click="emit('update:currency', cur)"
          :class="[
            currency === cur
              ? 'bg-amber-400 font-bold text-slate-950'
              : 'bg-surface text-slate-600',
            cur === 'USD' ? 'border-l-2 border-slate-950' : '',
          ]"
          class="min-h-[44px] px-3 font-mono text-xs sm:min-h-[36px]"
        >
          {{ cur }}
        </button>
      </div>
    </div>

    <div class="divide-y-2 divide-slate-950 border-2 border-slate-950">
      <button
        v-for="p in prices"
        :key="p.id"
        type="button"
        @click="emit('update:selectedPriceId', p.id)"
        class="flex min-h-[48px] w-full items-center justify-between p-3.5 text-left transition"
        :class="
          selectedPriceId === p.id ? 'bg-amber-50/70 font-medium' : 'bg-surface hover:bg-slate-50'
        "
      >
        <div>
          <div class="font-bold text-slate-950">{{ p.name }}</div>
          <div class="mt-0.5 font-mono text-[11px] text-slate-600">
            {{ t("pay.seatsLabel", { seats: p.maxSeats, type: p.licenseType }) }}
            <span v-if="p.creditsGrant">{{
              t("pay.creditsBonus", { credits: p.creditsGrant })
            }}</span>
          </div>
        </div>
        <div class="font-mono font-bold text-slate-950">
          {{
            p.pricingModel === "pwyw"
              ? "PWYW"
              : formatCurrency(currency === "USD" ? p.amountUsdCents : p.amountIdr, currency)
          }}
        </div>
      </button>
    </div>
  </div>
</template>
