<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useI18n } from "../../composables/useI18n";
import { apiJson, extractApiError, formatCurrency, formatTableDate } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";
import KpiStatCard from "../common/KpiStatCard.vue";

const props = defineProps<{
  appId: string;
}>();

const { t } = useI18n();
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
    emit("toast", extractApiError(e?.message, t("tx.loadFail")), "error");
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
      class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto bg-slate-100/80 p-4 sm:grid sm:grid-cols-2 sm:overflow-visible lg:grid-cols-4 lg:p-6"
    >
      <KpiStatCard
        :label="t('tx.totalTx')"
        :value="summary.count"
        :hint="t('tx.totalTxHint')"
        snapMobile
      />
      <KpiStatCard
        :label="t('tx.totalGmv')"
        :value="formatCurrency(summary.totalGrossCents, 'IDR')"
        :hint="t('tx.totalGmvHint')"
        snapMobile
      />
      <KpiStatCard
        :label="t('tx.totalFee')"
        :value="formatCurrency(summary.totalFeeCents, 'IDR')"
        :hint="t('tx.totalFeeHint')"
        snapMobile
      />
      <KpiStatCard
        :label="t('tx.netRevenue')"
        :value="formatCurrency(summary.totalNetCents, 'IDR')"
        :hint="t('tx.netRevenueHint')"
        highlight
        snapMobile
      />
    </div>

    <div class="bg-surface">
      <div
        class="flex items-center justify-between border-b border-slate-950 bg-slate-50 px-4 py-2.5 lg:px-6"
      >
        <span class="font-mono text-xs font-extrabold uppercase text-slate-950">
          {{ t("tx.historyTitle", { count: transactions.length }) }}
        </span>
        <button
          type="button"
          :disabled="loading"
          @click="loadTransactions"
          class="inline-flex h-8 items-center border-2 border-slate-950 bg-surface px-3 text-xs font-extrabold text-slate-950 hover:bg-slate-100"
        >
          {{ loading ? t("tx.loading") : t("tx.reload") }}
        </button>
      </div>
      <div class="overflow-x-auto">
        <table class="w-full border-collapse text-left">
          <thead>
            <tr
              class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
            >
              <th class="px-4 lg:px-5">{{ t("tx.colCustomer") }}</th>
              <th class="px-4 lg:px-5">{{ t("tx.colProvider") }}</th>
              <th class="px-4 lg:px-5">{{ t("tx.colGross") }}</th>
              <th class="px-4 lg:px-5">{{ t("tx.colNet") }}</th>
              <th class="px-4 lg:px-5">{{ t("tx.colDate") }}</th>
              <th class="px-4 text-right lg:px-5">{{ t("tx.colStatus") }}</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200 text-xs">
            <tr v-if="transactions.length === 0">
              <td colspan="6" class="py-10 text-center text-slate-600">
                {{ t("tx.empty") }}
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
