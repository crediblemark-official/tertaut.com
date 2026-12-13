<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { apiJson, extractApiError, formatCurrency, formatTableDate } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";

const props = defineProps<{
  appId: string;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
}>();

const transactions = ref<any[]>([]);
const summary = ref({
  count: 0,
  totalGrossCents: 0,
  totalFeeCents: 0,
  totalNetCents: 0,
  refundedCount: 0,
});
const loading = ref(false);

async function loadTransactions() {
  loading.value = true;
  try {
    const res = await apiJson<any>(`/v1/products/${encodeURIComponent(props.appId)}/transactions`);
    transactions.value = res.transactions || [];
    if (res.summary) summary.value = res.summary;
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memuat transaksi produk"), "error");
  } finally {
    loading.value = false;
  }
}

watch(() => props.appId, loadTransactions);
onMounted(loadTransactions);
</script>

<template>
  <section class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <div
      class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto p-4 sm:grid sm:grid-cols-2 sm:overflow-visible lg:grid-cols-4 lg:p-6"
    >
      <div
        class="min-w-[76%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
      >
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Total Transaksi
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ summary.count }}
        </div>
      </div>
      <div
        class="min-w-[76%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
      >
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Total GMV
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ formatCurrency(summary.totalGrossCents, "IDR") }}
        </div>
      </div>
      <div
        class="min-w-[76%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
      >
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Total Fee
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ formatCurrency(summary.totalFeeCents, "IDR") }}
        </div>
      </div>
      <div
        class="min-w-[76%] shrink-0 snap-start border-2 border-slate-950 bg-amber-300 p-4 wa-cta-offset sm:min-w-0"
      >
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950">
          Pendapatan Bersih
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ formatCurrency(summary.totalNetCents, "IDR") }}
        </div>
      </div>
    </div>

    <div class="bg-surface">
      <div
        class="flex items-center justify-between border-b border-slate-950 bg-slate-50 px-4 py-2.5 lg:px-6"
      >
        <span class="font-mono text-xs font-extrabold uppercase text-slate-950">
          Riwayat Transaksi ({{ transactions.length }})
        </span>
        <button
          type="button"
          :disabled="loading"
          @click="loadTransactions"
          class="inline-flex h-8 items-center border-2 border-slate-950 bg-surface px-3 text-xs font-extrabold text-slate-950 hover:bg-slate-100"
        >
          {{ loading ? "Memuat..." : "Muat Ulang" }}
        </button>
      </div>
      <div class="overflow-x-auto">
        <table class="w-full border-collapse text-left">
          <thead>
            <tr
              class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
            >
              <th class="px-4 lg:px-5">Pelanggan</th>
              <th class="px-4 lg:px-5">Provider</th>
              <th class="px-4 lg:px-5">Nominal</th>
              <th class="px-4 lg:px-5">Bersih</th>
              <th class="px-4 lg:px-5">Tanggal</th>
              <th class="px-4 text-right lg:px-5">Status</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200 text-xs">
            <tr v-if="transactions.length === 0">
              <td colspan="6" class="py-10 text-center text-slate-600">
                Belum ada transaksi untuk produk ini.
              </td>
            </tr>
            <tr v-for="tx in transactions" :key="tx.id" class="h-12 hover:bg-slate-50">
              <td class="px-4 lg:px-5">
                <div class="font-bold text-slate-950">{{ tx.customerEmail || "-" }}</div>
                <div v-if="tx.licenseKey" class="font-mono text-[11px] text-slate-500">
                  {{ tx.licenseKey }}
                </div>
              </td>
              <td class="px-4 font-mono text-[11px] text-slate-700 lg:px-5">{{ tx.provider }}</td>
              <td class="px-4 font-mono font-bold tabular-nums lg:px-5">
                {{ formatCurrency(tx.grossAmountCents, tx.currency) }}
              </td>
              <td class="px-4 font-mono tabular-nums text-slate-700 lg:px-5">
                {{ formatCurrency(tx.netAmountCents, tx.currency) }}
              </td>
              <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-5">
                {{ formatTableDate(tx.createdAt) }}
              </td>
              <td class="px-4 text-right lg:px-5">
                <AppBadge variant="signal" :tone="tx.refundedAt ? 'danger' : 'success'">
                  {{ tx.refundedAt ? "REFUNDED" : "SETTLED" }}
                </AppBadge>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </section>
</template>
