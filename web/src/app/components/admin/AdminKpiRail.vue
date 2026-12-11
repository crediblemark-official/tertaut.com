<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";
import { formatCurrency } from "../../lib/api";
import AppIcon from "../AppIcon.vue";

const { t } = useI18n();

defineProps<{
  buildersCount: number;
  productsCount: number;
  activeLicensesCount: number;
  pendingPayoutsCount: number;
  pendingPayoutsCents: number;
  totalGrossCents?: number;
  totalPlatformFeeCents?: number;
}>();

const emit = defineEmits<{
  openPayouts: [];
  openTransactions: [];
}>();
</script>

<template>
  <div
    class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto bg-slate-100/80 p-4 sm:grid sm:grid-cols-2 sm:overflow-visible lg:grid-cols-5 lg:p-6"
  >
    <div
      class="min-w-[74%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
    >
      <div class="flex items-center justify-between">
        <span
          class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700"
          >{{ t("admin.kpiBuilders") }}</span
        >
        <span class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-slate-100"
          ><AppIcon name="users" :size="13"
        /></span>
      </div>
      <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums">{{ buildersCount }}</div>
    </div>
    <div
      class="min-w-[74%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
    >
      <div class="flex items-center justify-between">
        <span
          class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700"
          >{{ t("admin.kpiProducts") }}</span
        >
        <span class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-slate-100"
          ><AppIcon name="layers" :size="13"
        /></span>
      </div>
      <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums">{{ productsCount }}</div>
    </div>
    <div
      class="min-w-[74%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
    >
      <div class="flex items-center justify-between">
        <span
          class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700"
          >{{ t("admin.kpiActiveLicenses") }}</span
        >
        <span
          class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-emerald-100 text-emerald-800"
          ><AppIcon name="key" :size="13"
        /></span>
      </div>
      <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums">
        {{ activeLicensesCount }}
      </div>
    </div>
    <button
      type="button"
      @click="emit('openTransactions')"
      class="flex min-w-[74%] shrink-0 snap-start flex-col justify-between border-2 border-slate-950 bg-surface p-4 text-left wa-cta-offset transition hover:-translate-y-0.5 hover:bg-slate-50 sm:min-w-0"
    >
      <div class="flex w-full items-center justify-between">
        <span
          class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700"
          >{{ t("admin.kpiGmv") }}</span
        >
        <span
          class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-emerald-100 text-emerald-800"
          ><AppIcon name="receipt" :size="13"
        /></span>
      </div>
      <div class="mt-3 truncate font-mono text-xl font-extrabold tabular-nums">
        {{ formatCurrency(totalGrossCents || 0, "IDR") }}
      </div>
      <div class="mt-1 font-mono text-[11px] text-slate-600">
        Fee: {{ formatCurrency(totalPlatformFeeCents || 0, "IDR") }}
      </div>
    </button>
    <button
      type="button"
      @click="emit('openPayouts')"
      class="flex min-w-[74%] shrink-0 snap-start flex-col justify-between border-2 border-slate-950 bg-amber-300 p-4 text-left wa-cta-offset transition hover:-translate-y-0.5 hover:bg-amber-200 sm:min-w-0"
    >
      <div class="flex w-full items-center justify-between">
        <span
          class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950"
          >{{ t("admin.kpiPendingPayouts") }}</span
        >
        <span class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-surface"
          ><AppIcon name="landmark" :size="13"
        /></span>
      </div>
      <div class="mt-3 truncate font-mono text-2xl font-extrabold tabular-nums">
        {{ pendingPayoutsCount }} · {{ formatCurrency(pendingPayoutsCents, "IDR") }}
      </div>
    </button>
  </div>
</template>
