<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";
import KpiStatCard from "../common/KpiStatCard.vue";

const { t } = useI18n();

defineProps<{
  productsCount: number;
  totalActive: number;
  totalLicenses?: number;
  inactiveLicenses?: number;
}>();
</script>

<template>
  <div
    class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto bg-slate-100/80 p-4 sm:grid sm:grid-cols-2 sm:overflow-visible lg:grid-cols-4 lg:p-6"
  >
    <KpiStatCard
      :label="t('kpi.totalProducts')"
      :value="productsCount"
      hint="Produk Lisensi"
      icon="layers"
      snapMobile
    />
    <KpiStatCard
      :label="t('kpi.activeLicenses')"
      :value="totalActive"
      hint="Lisensi aktif"
      hintTone="success"
      icon="key"
      snapMobile
    />
    <KpiStatCard
      label="Total Lisensi"
      :value="totalLicenses ?? totalActive"
      hint="Seluruh kunci terbit"
      icon="receipt"
      snapMobile
    />
    <KpiStatCard
      label="Nonaktif / Revoked"
      :value="inactiveLicenses ?? 0"
      hint="Revoked / expired"
      icon="shield"
      snapMobile
    />
  </div>
</template>
