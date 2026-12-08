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
  <section class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <!-- 3-Card Bento KPI Grid -->
    <div class="grid grid-cols-1 gap-4 p-4 sm:grid-cols-3 lg:p-6">
      <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Paket Harga Aktif (SKU)
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ prices.length }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] text-slate-600">Dual-currency IDR &amp; USD</div>
      </div>

      <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Kupon Diskon Aktif
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ coupons.length }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] text-slate-600">
          Promo &amp; Purchasing Power Parity
        </div>
      </div>

      <div
        class="flex flex-col justify-between gap-2 border-2 border-slate-950 bg-amber-300 p-4 wa-cta-offset"
      >
        <div>
          <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950">
            Hosted Checkout
          </div>
          <p class="mt-1 truncate font-mono text-xs font-bold text-slate-900">
            /pay/?app={{ appId }}
          </p>
        </div>
        <a :href="`/pay/?app=${encodeURIComponent(appId)}`" target="_blank">
          <AppButton block size="sm" variant="primary">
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
