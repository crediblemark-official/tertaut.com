<script setup lang="ts">
import { copyText, formatCurrency } from "../lib/api";
import { useI18n } from "../composables/useI18n";
import type { LivePayState } from "../lib/payCheckoutTypes";
import AppButton from "./common/AppButton.vue";

const { t } = useI18n();

defineProps<{
  payment: LivePayState;
}>();

const emit = defineEmits<{
  cancel: [];
}>();
</script>

<template>
  <div class="mt-5 space-y-4 border-2 border-slate-950 bg-slate-50 p-4 text-xs">
    <div class="flex items-center justify-between border-b border-slate-200 pb-2.5">
      <span class="font-mono text-[11px] font-bold uppercase text-amber-700">
        {{
          payment.paymentMethod === "qris"
            ? t("pay.scanQris")
            : t("pay.vaNumber", { bank: payment.bankCode || "BNI" })
        }}
      </span>
      <span class="font-mono text-sm font-extrabold text-slate-950">
        {{ formatCurrency(payment.amountCents, payment.currency) }}
      </span>
    </div>

    <div
      v-if="payment.paymentMethod === 'qris' && payment.qrDataUrl"
      class="flex flex-col items-center py-2"
    >
      <img :src="payment.qrDataUrl" alt="QRIS Pembayaran" class="h-56 w-56" />
    </div>

    <div
      v-else-if="payment.paymentMethod === 'va'"
      class="flex items-center justify-between border-2 border-slate-950 bg-surface p-3.5"
    >
      <div>
        <p class="font-mono text-[10px] font-bold uppercase text-slate-600">
          {{ t("pay.vaNumber", { bank: payment.bankCode || "BNI" }) }}
        </p>
        <p class="mt-1 font-mono text-base font-extrabold text-slate-950">
          {{ payment.accountNumber || t("pay.notAvailable") }}
        </p>
      </div>
      <AppButton
        v-if="payment.accountNumber"
        variant="secondary"
        size="sm"
        @click="copyText(payment.accountNumber)"
      >
        {{ t("pay.copy") }}
      </AppButton>
    </div>

    <div class="flex items-center justify-between border-t border-slate-200 pt-2.5">
      <span class="font-mono text-[11px] text-slate-600">{{ t("pay.waitingPay") }}</span>
      <button
        type="button"
        @click="emit('cancel')"
        class="font-mono text-[11px] font-bold text-slate-700 underline"
      >
        {{ t("pay.changeMethod") }}
      </button>
    </div>
  </div>
</template>
