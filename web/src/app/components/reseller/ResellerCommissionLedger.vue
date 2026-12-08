<script setup lang="ts">
defineProps<{
  commissionLedger: any;
}>();
</script>

<template>
  <div v-if="commissionLedger" class="space-y-3 border-t border-slate-200 px-4 py-6 sm:px-6">
    <h2 class="text-sm font-bold text-slate-950">Saldo &amp; Ledger Komisi</h2>
    <div class="flex flex-wrap gap-3 text-xs">
      <div
        v-for="(bal, cur) in commissionLedger.balancesByCurrency || {}"
        :key="String(cur)"
        class="rounded-lg border border-slate-200 bg-slate-50 px-3 py-2 font-mono"
      >
        <span class="font-bold">{{ cur }}</span
        >: Tersedia
        <span class="font-bold text-emerald-700">{{ bal.availableBalanceCents }}</span>
        (Total {{ bal.totalEarnedCents }}, Dibayar {{ bal.totalPaidCents }})
      </div>
    </div>
    <div
      v-if="commissionLedger.entries?.length"
      class="max-h-48 overflow-y-auto rounded-lg border border-slate-200"
    >
      <table class="w-full text-left font-mono text-[11px]">
        <thead class="bg-slate-50 text-slate-600">
          <tr>
            <th class="px-2.5 py-1.5">Tipe</th>
            <th class="px-2.5 py-1.5">Pelanggan</th>
            <th class="px-2.5 py-1.5">Komisi</th>
            <th class="px-2.5 py-1.5">Status</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200">
          <tr v-for="e in commissionLedger.entries" :key="e.id">
            <td class="px-2.5 py-1.5">{{ e.entryType }}</td>
            <td class="px-2.5 py-1.5">{{ e.customerEmail }}</td>
            <td class="px-2.5 py-1.5">{{ e.commissionAmountCents }} {{ e.currency }}</td>
            <td class="px-2.5 py-1.5">{{ e.status }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
