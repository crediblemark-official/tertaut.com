<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";
import AppIcon from "../AppIcon.vue";

const { t } = useI18n();

defineProps<{
  productsCount: number;
  totalActive: number;
  totalLicenses?: number;
  inactiveLicenses?: number;
}>();
</script>

<template>
  <div class="grid grid-cols-1 gap-3.5 bg-slate-100/80 p-4 sm:grid-cols-2 lg:grid-cols-4 lg:p-6">
    <article class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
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
      <p class="mt-2 font-mono text-[11px] font-medium text-slate-600">Produk Lisensi</p>
    </article>

    <article class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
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
      <p class="mt-2 font-mono text-[11px] font-bold text-emerald-700">Lisensi aktif</p>
    </article>

    <article class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
      <div class="flex items-center justify-between gap-2">
        <span class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Total Lisensi
        </span>
        <span class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-slate-100">
          <AppIcon name="receipt" :size="13" />
        </span>
      </div>
      <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums text-slate-950">
        {{ totalLicenses ?? totalActive }}
      </div>
      <p class="mt-2 font-mono text-[11px] font-medium text-slate-600">Seluruh kunci terbit</p>
    </article>

    <article class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
      <div class="flex items-center justify-between gap-2">
        <span class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Nonaktif / Revoked
        </span>
        <span
          class="flex h-6 w-6 items-center justify-center border border-slate-950 bg-amber-100 text-amber-800"
        >
          <AppIcon name="shield" :size="13" />
        </span>
      </div>
      <div class="mt-3 font-mono text-3xl font-extrabold tabular-nums text-slate-950">
        {{ inactiveLicenses ?? 0 }}
      </div>
      <p class="mt-2 font-mono text-[11px] font-medium text-slate-600">Revoked / expired</p>
    </article>
  </div>
</template>
