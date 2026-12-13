<script setup lang="ts">
import { formatCurrency } from "../../../lib/api";
import { useI18n } from "../../../composables/useI18n";
import KpiStatCard from "../../common/KpiStatCard.vue";

defineProps<{
  balance: {
    availableCents: number;
    pendingCents: number;
    heldCents: number;
    payoutsCents: number;
  };
  viewMode: "live" | "test";
}>();

const { t } = useI18n();
</script>

<template>
  <div
    class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto bg-slate-100/80 p-4 sm:grid sm:grid-cols-2 sm:overflow-visible lg:grid-cols-4 lg:p-6"
  >
    <KpiStatCard
      :label="t('managedPayment.kpiAvailable')"
      :value="formatCurrency(balance.availableCents, 'IDR')"
      :hint="
        viewMode === 'test'
          ? t('managedPayment.kpiAvailableTest')
          : t('managedPayment.kpiAvailableLive')
      "
      highlight
      snapMobile
    />
    <KpiStatCard
      :label="t('managedPayment.kpiPending')"
      :value="formatCurrency(balance.pendingCents, 'IDR')"
      :hint="t('managedPayment.kpiPendingHint')"
      snapMobile
    />
    <KpiStatCard
      :label="t('managedPayment.kpiHeld')"
      :value="formatCurrency(balance.heldCents, 'IDR')"
      :hint="t('managedPayment.kpiHeldHint')"
      snapMobile
    />
    <KpiStatCard
      :label="t('managedPayment.kpiPayouts')"
      :value="formatCurrency(balance.payoutsCents, 'IDR')"
      :hint="t('managedPayment.kpiPayoutsHint')"
      snapMobile
    />
  </div>
</template>
