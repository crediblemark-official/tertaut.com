<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppButton from "../common/AppButton.vue";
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
    <div class="grid grid-cols-1 gap-4 p-4 sm:grid-cols-2 lg:grid-cols-4 lg:p-6">
      <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Paket Harga Aktif (SKU)
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ prices.length }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] text-slate-600">Katalog harga produk</div>
      </div>

      <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Cakupan Mata Uang
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ idrCount }} IDR · {{ usdCount }} USD
        </div>
        <div class="mt-1.5 font-mono text-[11px] text-slate-600">Dual-currency siap jual</div>
      </div>

      <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Model Penagihan
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ recurringCount }} / {{ Math.max(0, prices.length - recurringCount) }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] text-slate-600">Langganan / Sekali bayar</div>
      </div>

      <div
        v-if="checkoutSource === 'managed_payment'"
        class="flex flex-col justify-between gap-2 border-2 border-slate-950 bg-amber-300 p-4 wa-cta-offset"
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
        class="flex flex-col justify-between gap-3 border-2 border-dashed border-slate-400 bg-surface p-4"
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
