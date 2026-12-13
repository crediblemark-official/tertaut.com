<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppButton from "../common/AppButton.vue";
import KpiStatCard from "../common/KpiStatCard.vue";
import PlanCatalogSection from "./pricing/PlanCatalogSection.vue";

const props = defineProps<{
  appId: string;
  useManagedPayment?: boolean;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  refresh: [];
}>();

const prices = ref<any[]>([]);
const loading = ref(false);
const checkoutSource = computed(() => (props.useManagedPayment ? "managed_payment" : "none"));
const idrCount = computed(() => prices.value.filter((p) => (p.currency || "IDR") === "IDR").length);
const usdCount = computed(() => prices.value.filter((p) => p.currency === "USD").length);
const recurringCount = computed(
  () =>
    prices.value.filter((p) => p.licenseType === "subscription" || Boolean(p.billingInterval))
      .length
);

async function loadAll() {
  loading.value = true;
  try {
    const aid = encodeURIComponent(props.appId);
    const pRes = await apiJson<any>(`/v1/products/${aid}/prices`);
    prices.value = pRes.prices || [];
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
    <!-- 4-Card Bento KPI Grid -->
    <div
      class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto bg-slate-100/80 p-4 sm:grid sm:grid-cols-2 sm:overflow-visible lg:grid-cols-4 lg:p-6"
    >
      <KpiStatCard
        label="Paket Harga Aktif (SKU)"
        :value="prices.length"
        hint="Katalog harga produk"
        snapMobile
      />
      <KpiStatCard
        label="Cakupan Mata Uang"
        :value="`${idrCount} IDR · ${usdCount} USD`"
        hint="Dual-currency siap jual"
        snapMobile
      />
      <KpiStatCard
        label="Model Penagihan"
        :value="`${recurringCount} / ${Math.max(0, prices.length - recurringCount)}`"
        hint="Langganan / Sekali bayar"
        snapMobile
      />

      <div
        v-if="checkoutSource === 'managed_payment'"
        class="flex min-h-[124px] min-w-[78%] shrink-0 snap-start flex-col justify-between gap-2 border-2 border-slate-950 bg-amber-300 p-4 wa-cta-offset sm:min-w-0"
      >
        <div>
          <div class="flex items-center justify-between gap-2">
            <span
              class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950"
            >
              Checkout Lisensi · Managed Payment
            </span>
          </div>
          <p class="mt-1 truncate font-mono text-xs font-bold text-slate-900">
            /pay/?app={{ appId }}
          </p>
        </div>
        <a
          :href="`/pay/?app=${encodeURIComponent(appId)}`"
          target="_blank"
          rel="noopener noreferrer"
        >
          <AppButton block size="sm" variant="primary">
            <span>Buka Checkout</span>
            <AppIcon name="arrow-right" :size="14" />
          </AppButton>
        </a>
      </div>

      <div
        v-else
        class="flex min-h-[124px] min-w-[78%] shrink-0 snap-start flex-col justify-between gap-3 border-2 border-dashed border-slate-400 bg-surface p-4 sm:min-w-0"
      >
        <div>
          <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
            Checkout belum dihubungkan
          </div>
          <p class="mt-1 text-xs text-slate-600">
            Lisensi tetap dapat digunakan mandiri. Hubungkan ke Managed Payment jika Anda ingin
            menjualnya melalui checkout Tertaut.
          </p>
        </div>
        <a :href="`/dashboard/p/${encodeURIComponent(appId)}/settings`" class="block">
          <AppButton block size="sm" variant="secondary"> Atur Sumber Checkout → </AppButton>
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
  </section>
</template>
