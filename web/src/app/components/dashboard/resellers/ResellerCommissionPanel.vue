<script setup lang="ts">
import { formatTableDate } from "../../../lib/api";
import AppButton from "../../common/AppButton.vue";
import AppSelect from "../../common/AppSelect.vue";
import { useI18n } from "../../../composables/useI18n";

const { t } = useI18n();

defineProps<{
  loading: boolean;
  ledger: any;
  payoutCurrency: string;
  payoutAmount: string;
  paying: boolean;
}>();

const emit = defineEmits<{
  "update:payoutCurrency": [v: string];
  "update:payoutAmount": [v: string];
  submitPayout: [];
}>();
</script>

<template>
  <div class="space-y-3 border-t border-slate-200 pt-3">
    <div v-if="loading" class="text-xs text-slate-500">{{ t("resellerSub.ledger.loading") }}</div>
    <template v-else-if="ledger">
      <div class="flex flex-wrap gap-3 text-xs">
        <div
          v-for="(bal, cur) in ledger.balancesByCurrency || {}"
          :key="String(cur)"
          class="border border-slate-300 bg-slate-50 px-2.5 py-1.5 font-mono"
        >
          <span class="font-bold">{{ cur }}</span
          >: {{ t("resellerSub.ledger.available") }}
          <span class="font-bold text-emerald-700">{{ bal.availableBalanceCents }}</span>
          ({{ t("resellerSub.ledger.total") }} {{ bal.totalEarnedCents }},
          {{ t("resellerSub.ledger.paid") }} {{ bal.totalPaidCents }})
        </div>
      </div>
      <form @submit.prevent="emit('submitPayout')" class="flex flex-wrap items-center gap-2">
        <AppSelect
          :modelValue="payoutCurrency"
          @update:modelValue="(v) => emit('update:payoutCurrency', v)"
          size="sm"
          mono
        >
          <option value="IDR">IDR</option>
          <option value="USD">USD</option>
        </AppSelect>
        <input
          :value="payoutAmount"
          @input="emit('update:payoutAmount', ($event.target as HTMLInputElement).value)"
          type="number"
          min="1"
          required
          :placeholder="t('resellerSub.ledger.payoutPlaceholder')"
          class="min-h-[40px] min-w-0 flex-1 rounded-none border-2 border-slate-950 bg-surface px-2.5 text-xs sm:w-40 sm:flex-none"
        />
        <AppButton type="submit" size="sm" variant="accent" :loading="paying">
          {{ t("resellerSub.ledger.submitPayout") }}
        </AppButton>
      </form>
      <div
        v-if="ledger.entries?.length"
        class="max-h-40 overflow-x-auto overflow-y-auto border-2 border-slate-950"
      >
        <table class="w-full text-left font-mono text-[11px]">
          <thead class="bg-slate-50 text-slate-600">
            <tr>
              <th class="px-2 py-1">{{ t("resellerSub.ledger.colType") }}</th>
              <th class="px-2 py-1">{{ t("resellerSub.ledger.colEmail") }}</th>
              <th class="px-2 py-1">{{ t("resellerSub.ledger.colCommission") }}</th>
              <th class="px-2 py-1">{{ t("resellerSub.ledger.colStatus") }}</th>
              <th class="px-2 py-1">{{ t("resellerSub.ledger.colDate") }}</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200">
            <tr v-for="e in ledger.entries" :key="e.id">
              <td class="px-2 py-1">{{ e.entryType }}</td>
              <td class="px-2 py-1">{{ e.customerEmail }}</td>
              <td class="px-2 py-1">{{ e.commissionAmountCents }} {{ e.currency }}</td>
              <td class="px-2 py-1">{{ e.status }}</td>
              <td class="px-2 py-1 whitespace-nowrap text-slate-600">
                {{ formatTableDate(e.createdAt) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>
  </div>
</template>
