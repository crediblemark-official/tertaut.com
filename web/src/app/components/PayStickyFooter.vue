<script setup lang="ts">
import { useI18n } from "../composables/useI18n";
import { formatCurrency } from "../lib/api";
import AppButton from "./common/AppButton.vue";

const { t } = useI18n();

defineProps<{
  subtotalAmount: number;
  currency: "IDR" | "USD";
  appliedCoupon: { code: string; discountAmount: number } | null;
  formattedTotal: string;
  busy: boolean;
  activeTestMode: boolean;
  primaryBtnStyle?: Record<string, string>;
  websiteUrl?: string;
  brandName?: string;
  invoiceFooter?: string;
}>();
</script>

<template>
  <div
    class="sticky bottom-0 z-20 space-y-3 border-t-2 border-slate-950 bg-surface/95 px-4 pt-3 pb-[calc(0.875rem+env(safe-area-inset-bottom))] backdrop-blur-md sm:static sm:bg-transparent sm:px-6 sm:pt-4 sm:pb-5"
  >
    <div class="space-y-1 font-mono text-xs text-slate-600">
      <div class="flex justify-between">
        <span>{{ t("pay.subtotal") }}</span>
        <span>{{ formatCurrency(subtotalAmount, currency) }}</span>
      </div>
      <div v-if="appliedCoupon" class="flex justify-between text-emerald-700">
        <span>{{ t("pay.discount", { code: appliedCoupon.code }) }}</span>
        <span>-{{ formatCurrency(appliedCoupon.discountAmount, currency) }}</span>
      </div>
      <div class="flex justify-between pt-1 text-sm font-bold text-slate-950">
        <span>{{ t("pay.total") }}</span>
        <span>{{ formattedTotal }}</span>
      </div>
    </div>
    <AppButton type="submit" block :loading="busy" :style="primaryBtnStyle">
      {{
        activeTestMode
          ? t("pay.simPay", { amount: formattedTotal })
          : t("pay.pay", { amount: formattedTotal })
      }}
    </AppButton>
    <div
      class="flex flex-wrap items-center justify-center gap-2 pt-0.5 text-center text-[11px] text-slate-500"
    >
      <span>{{
        t("pay.processedBy", { provider: currency === "USD" ? "Polar.sh" : "Xendit" })
      }}</span>
      <a
        v-if="websiteUrl"
        :href="websiteUrl"
        target="_blank"
        rel="noopener"
        class="font-semibold text-slate-700 underline"
      >
        {{ brandName || t("pay.officialSite") }}
      </a>
    </div>
    <p v-if="invoiceFooter" class="text-center text-[11px] text-slate-500">
      {{ invoiceFooter }}
    </p>
  </div>
</template>
