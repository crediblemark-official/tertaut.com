<script setup lang="ts">
import { formatCurrency } from "../../../lib/api";
import { useI18n } from "../../../composables/useI18n";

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
    class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto p-4 sm:grid sm:grid-cols-2 sm:overflow-visible lg:grid-cols-4 lg:p-6"
  >
    <div
      class="min-w-[78%] shrink-0 snap-start border-2 border-slate-950 bg-amber-300 p-4 wa-cta-offset sm:min-w-0"
    >
      <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950">
        {{ t("managedPayment.kpiAvailable") }}
      </div>
      <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
        {{ formatCurrency(balance.availableCents, "IDR") }}
      </div>
      <div class="mt-1.5 font-mono text-[11px] font-bold text-slate-900">
        {{
          viewMode === "test"
            ? t("managedPayment.kpiAvailableTest")
            : t("managedPayment.kpiAvailableLive")
        }}
      </div>
    </div>
    <div
      class="min-w-[78%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
    >
      <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
        {{ t("managedPayment.kpiPending") }}
      </div>
      <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
        {{ formatCurrency(balance.pendingCents, "IDR") }}
      </div>
      <div class="mt-1.5 font-mono text-[11px] text-slate-600">
        {{ t("managedPayment.kpiPendingHint") }}
      </div>
    </div>
    <div
      class="min-w-[78%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
    >
      <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
        {{ t("managedPayment.kpiHeld") }}
      </div>
      <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
        {{ formatCurrency(balance.heldCents, "IDR") }}
      </div>
      <div class="mt-1.5 font-mono text-[11px] text-slate-600">
        {{ t("managedPayment.kpiHeldHint") }}
      </div>
    </div>
    <div
      class="min-w-[78%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
    >
      <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
        {{ t("managedPayment.kpiPayouts") }}
      </div>
      <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
        {{ formatCurrency(balance.payoutsCents, "IDR") }}
      </div>
      <div class="mt-1.5 font-mono text-[11px] text-slate-600">
        {{ t("managedPayment.kpiPayoutsHint") }}
      </div>
    </div>
  </div>
</template>
