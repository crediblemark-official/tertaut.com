<script setup lang="ts">
import { formatCurrency } from "../lib/api";
import { useI18n } from "../composables/useI18n";
import AppButton from "./common/AppButton.vue";

const { t } = useI18n();

defineProps<{
  couponCode: string;
  appliedCoupon: { code: string; discountAmount: number } | null;
  couponError: string;
  validating: boolean;
  currency: "IDR" | "USD";
}>();

const emit = defineEmits<{
  "update:couponCode": [v: string];
  apply: [];
  remove: [];
}>();
</script>

<template>
  <div class="space-y-1.5">
    <label for="chk-coupon" class="block font-semibold text-slate-700">{{
      t("pay.couponLabel")
    }}</label>
    <div
      v-if="appliedCoupon"
      class="flex items-center justify-between rounded-none border-2 border-slate-950 bg-emerald-50 px-3 py-2 font-mono"
    >
      <span>
        <strong>{{ appliedCoupon.code }}</strong> (-{{
          formatCurrency(appliedCoupon.discountAmount, currency)
        }})
      </span>
      <button
        type="button"
        @click="emit('remove')"
        class="min-h-[44px] px-2 font-semibold text-rose-700 underline sm:min-h-[32px]"
      >
        {{ t("pay.removeCoupon") }}
      </button>
    </div>
    <div v-else class="flex gap-2">
      <input
        id="chk-coupon"
        :value="couponCode"
        @input="emit('update:couponCode', ($event.target as HTMLInputElement).value)"
        placeholder="LAUNCH30"
        class="min-h-[44px] flex-1 rounded-none border-2 border-slate-950 bg-surface px-3 font-mono text-sm uppercase text-slate-950 focus:border-amber-600 focus:outline-none"
      />
      <AppButton variant="secondary" :loading="validating" @click="emit('apply')">
        {{ t("pay.applyCoupon") }}
      </AppButton>
    </div>
    <p v-if="couponError" class="text-xs text-rose-700">{{ couponError }}</p>
  </div>
</template>
