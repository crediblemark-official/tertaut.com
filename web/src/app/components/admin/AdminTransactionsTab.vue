<script setup lang="ts">
import { ref } from "vue";
import { formatCurrency } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";

const props = defineProps<{
  transactions: any[];
  busyId: string | null;
  search: string;
  trackFilter: string;
  daysFilter: string;
}>();

const emit = defineEmits<{
  "update:search": [v: string];
  "update:trackFilter": [v: string];
  "update:daysFilter": [v: string];
  refresh: [];
  refund: [id: string, reason: string];
}>();

function exportCsv() {
  const headers = [
    "id",
    "createdAt",
    "appId",
    "productName",
    "provider",
    "track",
    "customerEmail",
    "grossAmountCents",
    "feeCents",
    "netAmountCents",
    "currency",
    "licenseKey",
    "status",
  ];
  const esc = (v: unknown) => `"${String(v ?? "").replace(/"/g, '""')}"`;
  const lines = [
    headers.join(","),
    ...props.transactions.map((t) =>
      [
        t.id,
        t.createdAt,
        t.appId,
        t.productName,
        t.provider,
        t.track,
        t.customerEmail,
        t.grossAmountCents,
        t.feeCents,
        t.netAmountCents,
        t.currency,
        t.licenseKey,
        t.refundedAt ? "REFUNDED" : "SETTLED",
      ]
        .map(esc)
        .join(",")
    ),
  ];
  const blob = new Blob([lines.join("\n")], { type: "text/csv;charset=utf-8;" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `tertaut-transactions-${new Date().toISOString().slice(0, 10)}.csv`;
  a.click();
  URL.revokeObjectURL(url);
}

const confirmingId = ref<string | null>(null);
const refundReason = ref("Refund oleh operator admin");

function startRefund(id: string) {
  confirmingId.value = id;
  refundReason.value = "Refund oleh operator admin";
}

function submitRefund(id: string) {
  emit("refund", id, refundReason.value.trim() || "Refund oleh operator admin");
  confirmingId.value = null;
}
</script>

<template>
  <section class="bg-surface">
    <div
      class="flex flex-wrap items-center justify-between gap-3 border-b-2 border-slate-950 bg-surface px-4 py-2.5 lg:px-6"
    >
      <div class="flex flex-wrap items-center gap-2">
        <select
          :value="trackFilter"
          @change="emit('update:trackFilter', ($event.target as HTMLSelectElement).value)"
          class="h-9 border-2 border-slate-950 bg-surface px-3 font-mono text-xs font-bold text-slate-950"
        >
          <option value="ALL">Semua Track</option>
          <option value="managed_mor">Managed MoR</option>
          <option value="byo_gateway">BYO Gateway</option>
        </select>
        <select
          :value="daysFilter"
          @change="emit('update:daysFilter', ($event.target as HTMLSelectElement).value)"
          class="h-9 border-2 border-slate-950 bg-surface px-3 font-mono text-xs font-bold text-slate-950"
        >
          <option value="ALL">Semua Periode</option>
          <option value="7">7 Hari Terakhir</option>
          <option value="30">30 Hari Terakhir</option>
          <option value="90">90 Hari Terakhir</option>
        </select>
        <input
          :value="search"
          @input="emit('update:search', ($event.target as HTMLInputElement).value)"
          type="text"
          placeholder="Cari email, lisensi, appId..."
          class="h-10 w-full border-2 border-slate-950 bg-surface px-3 font-mono text-xs text-slate-950 placeholder:text-slate-400 sm:h-9 sm:w-56"
        />
      </div>
      <div class="flex items-center gap-2">
        <button
          type="button"
          @click="exportCsv"
          class="inline-flex h-9 items-center border-2 border-slate-950 bg-amber-300 px-3 text-xs font-extrabold text-slate-950 hover:bg-amber-200"
        >
          Export CSV
        </button>
        <button
          type="button"
          @click="emit('refresh')"
          class="inline-flex h-9 items-center border-2 border-slate-950 bg-surface px-3 text-xs font-extrabold text-slate-950 wa-btn-neo hover:bg-slate-50"
        >
          Muat Ulang
        </button>
      </div>
    </div>

    <div class="overflow-x-auto">
      <table class="w-full border-collapse text-left">
        <thead>
          <tr
            class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase tracking-wider text-slate-600"
          >
            <th class="px-4 lg:px-5">Produk &amp; Pelanggan</th>
            <th class="px-4 lg:px-5">Provider</th>
            <th class="px-4 lg:px-5">Gross</th>
            <th class="px-4 lg:px-5">Fee</th>
            <th class="px-4 lg:px-5">Status</th>
            <th class="px-4 text-right lg:px-5">Aksi</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 text-xs">
          <tr v-if="transactions.length === 0">
            <td colspan="6" class="py-10 text-center text-slate-600">
              Belum ada transaksi tercatat.
            </td>
          </tr>
          <tr v-for="tx in transactions" :key="tx.id" class="h-14 hover:bg-slate-50">
            <td class="px-4 lg:px-5">
              <div class="font-bold text-slate-950">{{ tx.productName }}</div>
              <div class="font-mono text-[11px] text-slate-600">
                {{ tx.customerEmail || "-" }}
                <span v-if="tx.licenseKey"> · {{ tx.licenseKey }}</span>
              </div>
            </td>
            <td class="px-4 font-mono text-[11px] text-slate-700 lg:px-5">
              {{ tx.provider }} ({{ tx.track }})
            </td>
            <td class="px-4 font-mono font-bold tabular-nums text-slate-950 lg:px-5">
              {{ formatCurrency(tx.grossAmountCents, tx.currency) }}
            </td>
            <td class="px-4 font-mono tabular-nums text-slate-700 lg:px-5">
              {{ formatCurrency(tx.feeCents, tx.currency) }}
            </td>
            <td class="px-4 lg:px-5">
              <AppBadge variant="signal" :tone="tx.refundedAt ? 'danger' : 'success'">
                {{ tx.refundedAt ? "REFUNDED" : "SETTLED" }}
              </AppBadge>
            </td>
            <td class="px-4 text-right lg:px-5">
              <div v-if="!tx.refundedAt" class="inline-flex items-center gap-1.5">
                <template v-if="confirmingId === tx.id">
                  <input
                    v-model="refundReason"
                    type="text"
                    class="h-9 w-32 border-2 border-slate-950 bg-surface px-2 font-mono text-[11px] sm:w-40"
                  />
                  <button
                    type="button"
                    :disabled="busyId === tx.id"
                    @click="submitRefund(tx.id)"
                    class="inline-flex min-h-[36px] items-center whitespace-nowrap border-2 border-slate-950 bg-rose-600 px-2.5 py-1 text-[11px] font-bold text-white"
                  >
                    Konfirmasi
                  </button>
                  <button
                    type="button"
                    @click="confirmingId = null"
                    class="inline-flex min-h-[36px] items-center whitespace-nowrap border-2 border-slate-950 bg-surface px-2.5 py-1 text-[11px] font-bold"
                  >
                    Batal
                  </button>
                </template>
                <button
                  v-else
                  type="button"
                  @click="startRefund(tx.id)"
                  class="inline-flex min-h-[36px] items-center whitespace-nowrap border-2 border-slate-950 bg-rose-50 px-2.5 py-1 text-[11px] font-extrabold text-rose-800 hover:bg-rose-100"
                >
                  Refund &amp; Cabut
                </button>
              </div>
              <span v-else class="font-mono text-[11px] text-slate-500">
                {{ tx.refundReason || "Refunded" }}
              </span>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>
