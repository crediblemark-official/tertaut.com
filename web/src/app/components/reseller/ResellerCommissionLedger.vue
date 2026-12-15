<script setup lang="ts">
import { formatTableDate } from "../../lib/api";
import { useI18n } from "../../composables/useI18n";

const { t } = useI18n();

defineProps<{
  commissionLedger: any;
}>();
</script>

<template>
  <div v-if="commissionLedger" class="space-y-3 border-t-2 border-slate-950 px-4 py-6 sm:px-6">
    <h2 class="text-sm font-bold text-slate-950">{{ t("resellerSub.ledger.title") }}</h2>
    <div class="flex flex-wrap gap-3 text-xs">
      <div
        v-for="(bal, cur) in commissionLedger.balancesByCurrency || {}"
        :key="String(cur)"
        class="rounded-none border-2 border-slate-950 bg-slate-50 px-3 py-2 font-mono"
      >
        <span class="font-bold">{{ cur }}</span
        >: {{ t("resellerSub.ledger.available") }}
        <span class="font-bold text-emerald-700">{{ bal.availableBalanceCents }}</span>
        ({{ t("resellerSub.ledger.total") }} {{ bal.totalEarnedCents }},
        {{ t("resellerSub.ledger.paid") }} {{ bal.totalPaidCents }})
      </div>
    </div>
    <div
      v-if="commissionLedger.entries?.length"
      class="-mx-4 max-h-48 overflow-x-auto overflow-y-auto border-y-2 border-slate-950 sm:mx-0 sm:border-2"
    >
      <table class="w-full text-left font-mono text-[11px]">
        <thead class="border-b-2 border-slate-950 bg-slate-50 text-slate-950">
          <tr>
            <th class="px-2.5 py-1.5">{{ t("resellerSub.ledger.colType") }}</th>
            <th class="px-2.5 py-1.5">{{ t("resellerSub.ledger.colCustomer") }}</th>
            <th class="px-2.5 py-1.5">{{ t("resellerSub.ledger.colCommission") }}</th>
            <th class="px-2.5 py-1.5">{{ t("resellerSub.ledger.colStatus") }}</th>
            <th class="px-2.5 py-1.5">{{ t("resellerSub.ledger.colDate") }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200">
          <tr v-for="e in commissionLedger.entries" :key="e.id">
            <td class="px-2.5 py-1.5">{{ e.entryType }}</td>
            <td class="px-2.5 py-1.5">{{ e.customerEmail }}</td>
            <td class="px-2.5 py-1.5">{{ e.commissionAmountCents }} {{ e.currency }}</td>
            <td class="px-2.5 py-1.5">{{ e.status }}</td>
            <td class="px-2.5 py-1.5 whitespace-nowrap text-slate-600">
              {{ formatTableDate(e.createdAt) }}
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
