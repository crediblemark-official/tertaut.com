<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import { formatCurrency } from "../../../lib/api";
import AppIcon from "../../AppIcon.vue";

const { t } = useI18n();

defineProps<{
  productsCount: number;
  totalActive: number;
  activeConnectorsCount: number;
  activeConnectorsText: string;
  availableCents: number;
}>();

const emit = defineEmits<{
  goPayout: [];
}>();
</script>

<template>
  <div
    class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto bg-slate-100/80 p-4 sm:grid sm:grid-cols-2 sm:overflow-visible lg:grid-cols-4 lg:p-6"
  >
    <div
      class="flex min-w-[76%] shrink-0 snap-start flex-col justify-between border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
    >
      <div class="flex items-center justify-between gap-2">
        <span class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          {{ t("kpi.totalProducts") }}
        </span>
        <span class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-slate-100">
          <AppIcon name="layers" :size="13" />
        </span>
      </div>
      <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums text-slate-950">
        {{ productsCount }}
      </div>
      <p class="mt-2 font-mono text-[11px] font-medium text-slate-600">Ed25519 keypair aktif</p>
    </div>

    <div
      class="flex min-w-[76%] shrink-0 snap-start flex-col justify-between border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
    >
      <div class="flex items-center justify-between gap-2">
        <span class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          {{ t("kpi.activeLicenses") }}
        </span>
        <span
          class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-emerald-100 text-emerald-800"
        >
          <AppIcon name="key" :size="13" />
        </span>
      </div>
      <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums text-slate-950">
        {{ totalActive }}
      </div>
      <p class="mt-2 font-mono text-[11px] font-bold text-emerald-700">Siap verifikasi offline</p>
    </div>

    <div
      class="flex min-w-[76%] shrink-0 snap-start flex-col justify-between border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
    >
      <div class="flex items-center justify-between gap-2">
        <span class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Konektor
        </span>
        <span class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-slate-100">
          <AppIcon name="plug" :size="13" />
        </span>
      </div>
      <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums text-slate-950">
        {{ activeConnectorsCount }}
      </div>
      <p class="mt-2 truncate font-mono text-[11px] font-medium text-slate-600">
        {{ activeConnectorsText }}
      </p>
    </div>

    <button
      type="button"
      @click="emit('goPayout')"
      class="group flex min-w-[76%] shrink-0 snap-start flex-col justify-between border-2 border-slate-950 bg-amber-300 p-4 text-left wa-cta-offset transition hover:-translate-y-0.5 hover:bg-amber-200 sm:min-w-0"
    >
      <div class="flex w-full items-center justify-between gap-2">
        <span class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950">
          {{ t("payout.availableSaldo") }}
        </span>
        <span class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-surface">
          <AppIcon name="landmark" :size="13" />
        </span>
      </div>
      <div
        class="mt-3 truncate font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl"
      >
        {{ formatCurrency(availableCents, "IDR") }}
      </div>
      <p class="mt-2 flex items-center gap-1 font-mono text-[11px] font-bold text-slate-950">
        <span>Settlement &amp; penarikan</span>
        <AppIcon
          name="arrow-right"
          :size="12"
          class="transition-transform group-hover:translate-x-0.5"
        />
      </p>
    </button>
  </div>
</template>
