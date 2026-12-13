<script setup lang="ts">
import { formatCurrency } from "../../../lib/api";
import { useI18n } from "../../../composables/useI18n";
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";

defineProps<{
  payments: any[];
  totalCount: number;
  loading: boolean;
  viewMode: "live" | "test";
  search: string;
}>();

const emit = defineEmits<{
  "update:search": [val: string];
  refresh: [];
  exportCsv: [];
  copyLink: [url: string];
  simulate: [paymentId: string, outcome: "paid" | "failed"];
}>();

const { t } = useI18n();

function formatDate(raw?: string | null): string {
  if (!raw) return "-";
  const d = new Date(raw);
  return Number.isNaN(d.getTime())
    ? "-"
    : d.toLocaleString("id-ID", { dateStyle: "medium", timeStyle: "short" });
}
</script>

<template>
  <div class="bg-surface">
    <div
      class="border-b-2 border-slate-950 bg-slate-100 lg:flex lg:items-stretch lg:justify-between"
    >
      <div class="flex min-w-0 flex-1 items-center justify-between gap-2 px-4 py-2 lg:px-6">
        <span class="truncate font-mono text-xs font-extrabold uppercase text-slate-950">
          {{ t("managedPayment.paymentsCount", { count: payments.length }) }}
        </span>
        <div class="flex items-center gap-2">
          <AppButton
            v-if="payments.length"
            size="sm"
            variant="secondary"
            @click="emit('exportCsv')"
          >
            CSV
          </AppButton>
          <AppButton size="sm" variant="secondary" :loading="loading" @click="emit('refresh')">
            {{ t("managedPayment.refresh") }}
          </AppButton>
        </div>
      </div>
      <div
        class="flex items-center gap-2 border-t-2 border-slate-950 px-4 lg:w-72 lg:border-l-2 lg:border-t-0 lg:px-5"
      >
        <AppIcon name="search" :size="14" class="shrink-0 text-slate-500" />
        <input
          :value="search"
          @input="emit('update:search', ($event.target as HTMLInputElement).value)"
          type="search"
          :aria-label="t('managedPayment.searchLabel')"
          :placeholder="t('managedPayment.searchPlaceholder')"
          class="min-h-[44px] w-full bg-transparent text-xs text-slate-950 placeholder:text-slate-500 focus:outline-none"
        />
      </div>
    </div>

    <div
      v-if="loading && !totalCount"
      class="divide-y divide-slate-200 p-4 lg:px-6"
      aria-busy="true"
    >
      <div v-for="n in 3" :key="n" class="flex h-12 items-center justify-between gap-4 py-2">
        <div class="h-4 w-40 animate-pulse bg-slate-200"></div>
        <div class="h-4 w-24 animate-pulse bg-slate-200"></div>
      </div>
    </div>
    <div v-else-if="!payments.length" class="p-10 text-center text-xs font-semibold text-slate-600">
      {{ t("managedPayment.emptyState", { mode: viewMode === "test" ? "TEST" : "LIVE" }) }}
    </div>
    <div v-else class="overflow-x-auto">
      <table class="w-full border-collapse text-left">
        <thead>
          <tr
            class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
          >
            <th class="px-4 lg:px-6">{{ t("managedPayment.colId") }}</th>
            <th class="px-4 lg:px-6">{{ t("managedPayment.colAmount") }}</th>
            <th class="px-4 lg:px-6">{{ t("managedPayment.colNet") }}</th>
            <th class="px-4 lg:px-6">{{ t("managedPayment.colStatus") }}</th>
            <th class="px-4 lg:px-6">{{ t("managedPayment.colDate") }}</th>
            <th class="px-4 text-right lg:px-6">{{ t("managedPayment.colAction") }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 text-xs">
          <tr v-for="p in payments" :key="p.paymentId" class="h-12 hover:bg-slate-50">
            <td class="px-4 py-2.5 lg:px-6">
              <div class="font-mono font-bold text-slate-950">{{ p.paymentId }}</div>
              <div class="font-mono text-[11px] text-slate-600">
                {{ p.orderId || "-" }}
                <span
                  v-if="p.sourceAppId"
                  class="ml-1 border border-slate-950 bg-amber-100 px-1 py-0.5 text-[10px] font-bold text-slate-950"
                >
                  {{ p.sourceAppId }}
                </span>
              </div>
            </td>
            <td class="px-4 font-mono font-semibold lg:px-6">
              {{ formatCurrency(p.amount, p.currency) }}
            </td>
            <td class="px-4 font-mono text-slate-700 lg:px-6">
              {{ formatCurrency(p.netAmount, p.currency) }}
            </td>
            <td class="px-4 lg:px-6">
              <AppBadge
                :tone="
                  p.status === 'paid'
                    ? 'success'
                    : p.status === 'failed' || p.status === 'expired'
                      ? 'danger'
                      : 'info'
                "
              >
                {{ p.status.toUpperCase() }}
              </AppBadge>
            </td>
            <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-6">
              {{ formatDate(p.paidAt || p.createdAt) }}
            </td>
            <td class="px-4 text-right lg:px-6">
              <div class="inline-flex flex-wrap justify-end gap-1.5">
                <AppButton
                  size="sm"
                  variant="secondary"
                  @click="emit('copyLink', p.paymentLinkUrl)"
                >
                  {{ t("managedPayment.copyLink") }}
                </AppButton>
                <template v-if="p.status === 'pending' && p.mode === 'sandbox'">
                  <AppButton
                    size="sm"
                    variant="accent"
                    @click="emit('simulate', p.paymentId, 'paid')"
                  >
                    {{ t("managedPayment.simPaid") }}
                  </AppButton>
                  <AppButton
                    size="sm"
                    variant="secondary"
                    @click="emit('simulate', p.paymentId, 'failed')"
                  >
                    {{ t("managedPayment.simFail") }}
                  </AppButton>
                </template>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
