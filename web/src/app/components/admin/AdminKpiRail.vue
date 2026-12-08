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
}>();

const emit = defineEmits<{
  openPayouts: [];
}>();
</script>

<template>
  <div class="grid grid-cols-2 gap-3.5 bg-slate-100/80 p-4 lg:grid-cols-4 lg:p-6">
    <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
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
    <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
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
    <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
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
      @click="emit('openPayouts')"
      class="flex flex-col justify-between border-2 border-slate-950 bg-amber-300 p-4 text-left wa-cta-offset transition hover:-translate-y-0.5 hover:bg-amber-200"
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
