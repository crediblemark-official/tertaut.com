<script setup lang="ts">
import { formatTableDate } from "../../../lib/api";
import AppButton from "../../common/AppButton.vue";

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
    <div v-if="loading" class="text-xs text-slate-500">Memuat ledger...</div>
    <template v-else-if="ledger">
      <div class="flex flex-wrap gap-3 text-xs">
        <div
          v-for="(bal, cur) in ledger.balancesByCurrency || {}"
          :key="String(cur)"
          class="border border-slate-300 bg-slate-50 px-2.5 py-1.5 font-mono"
        >
          <span class="font-bold">{{ cur }}</span
          >: Tersedia
          <span class="font-bold text-emerald-700">{{ bal.availableBalanceCents }}</span>
          (Total {{ bal.totalEarnedCents }}, Dibayar {{ bal.totalPaidCents }})
        </div>
      </div>
      <form @submit.prevent="emit('submitPayout')" class="flex flex-wrap items-center gap-2">
        <select
          :value="payoutCurrency"
          @change="emit('update:payoutCurrency', ($event.target as HTMLSelectElement).value)"
          class="min-h-[40px] rounded-none border-2 border-slate-950 bg-surface px-2.5 text-xs font-bold"
        >
          <option value="IDR">IDR</option>
          <option value="USD">USD</option>
        </select>
        <input
          :value="payoutAmount"
          @input="emit('update:payoutAmount', ($event.target as HTMLInputElement).value)"
          type="number"
          min="1"
          required
          placeholder="Nominal payout"
          class="min-h-[40px] min-w-0 flex-1 rounded-none border-2 border-slate-950 bg-surface px-2.5 text-xs sm:w-40 sm:flex-none"
        />
        <AppButton type="submit" size="sm" variant="accent" :loading="paying">
          Ajukan Payout
        </AppButton>
      </form>
      <div
        v-if="ledger.entries?.length"
        class="max-h-40 overflow-x-auto overflow-y-auto border-2 border-slate-950"
      >
        <table class="w-full text-left font-mono text-[11px]">
          <thead class="bg-slate-50 text-slate-600">
            <tr>
              <th class="px-2 py-1">Tipe</th>
              <th class="px-2 py-1">Email</th>
              <th class="px-2 py-1">Komisi</th>
              <th class="px-2 py-1">Status</th>
              <th class="px-2 py-1">Tanggal</th>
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
