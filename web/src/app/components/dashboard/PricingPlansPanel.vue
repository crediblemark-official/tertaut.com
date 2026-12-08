<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppButton from "../common/AppButton.vue";
import CouponCatalogSection from "./pricing/CouponCatalogSection.vue";
import PlanCatalogSection from "./pricing/PlanCatalogSection.vue";

const props = defineProps<{
  appId: string;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
}>();

const prices = ref<any[]>([]);
const coupons = ref<any[]>([]);
const loading = ref(false);

async function loadAll() {
  loading.value = true;
  try {
    const aid = encodeURIComponent(props.appId);
    const [pRes, cRes] = await Promise.all([
      apiJson<any>(`/v1/products/${aid}/prices`),
      apiJson<any>(`/v1/products/${aid}/coupons`),
    ]);
    prices.value = pRes.prices || [];
    coupons.value = cRes.coupons || [];
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memuat katalog harga"), "error");
  } finally {
    loading.value = false;
  }
}

watch(() => props.appId, loadAll);
onMounted(loadAll);
</script>

<template>
  <section class="divide-y divide-slate-200 bg-surface">
    <!-- KPI Rail -->
    <div
      class="flex snap-x snap-mandatory overflow-x-auto divide-x divide-slate-200 sm:grid sm:grid-cols-3 sm:overflow-visible"
    >
      <div class="min-w-[60%] shrink-0 snap-start p-4 sm:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          Paket Harga Aktif (SKU)
        </div>
        <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ prices.length }}
        </div>
        <div class="mt-1 text-xs text-slate-600">Dual-currency IDR &amp; USD</div>
      </div>

      <div class="min-w-[60%] shrink-0 snap-start p-4 sm:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          Kupon Diskon Aktif
        </div>
        <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ coupons.length }}
        </div>
        <div class="mt-1 text-xs text-slate-600">Promo &amp; Purchasing Power Parity</div>
      </div>

      <div
        class="flex min-w-[70%] shrink-0 snap-start flex-col justify-between gap-2 p-4 sm:min-w-0 lg:p-5"
      >
        <div>
          <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
            Hosted Checkout
          </div>
          <p class="mt-1 truncate font-mono text-xs text-slate-600">/pay/?app={{ appId }}</p>
        </div>
        <a :href="`/pay/?app=${encodeURIComponent(appId)}`" target="_blank">
          <AppButton block size="sm">
            <span>Buka Checkout</span>
            <AppIcon name="arrow-right" :size="14" />
          </AppButton>
        </a>
      </div>
    </div>

    <PlanCatalogSection
      :appId="appId"
      :prices="prices"
      :loading="loading"
      @toast="(m, v) => emit('toast', m, v)"
      @reload="loadAll"
    />

    <CouponCatalogSection
      :appId="appId"
      :coupons="coupons"
      @toast="(m, v) => emit('toast', m, v)"
      @reload="loadAll"
    />
  </section>
</template>
