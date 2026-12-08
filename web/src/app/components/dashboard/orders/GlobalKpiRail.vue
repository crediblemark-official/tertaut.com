<script setup lang="ts">
import { formatCurrency } from "../../../lib/api";

defineProps<{
  productsCount: number;
  totalActive: number;
  activeConnectorsCount: number;
  activeConnectorsText: string;
  availableCents: number;
}>();

const emit = defineEmits<{
  goPayout: [];
}>();
</script>

<template>
  <div
    class="flex snap-x snap-mandatory overflow-x-auto divide-x divide-slate-200 lg:grid lg:grid-cols-4 lg:overflow-visible"
  >
    <div class="min-w-[56%] shrink-0 snap-start p-4 sm:min-w-[40%] lg:min-w-0 lg:p-5">
      <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
        Total Produk
      </div>
      <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
        {{ productsCount }}
      </div>
      <div class="mt-1 text-xs text-slate-600">Ed25519 keypair per produk</div>
    </div>

    <div class="min-w-[56%] shrink-0 snap-start p-4 sm:min-w-[40%] lg:min-w-0 lg:p-5">
      <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
        Lisensi Aktif
      </div>
      <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
        {{ totalActive }}
      </div>
      <div class="mt-1 text-xs font-medium text-emerald-700">Siap verifikasi offline</div>
    </div>

    <div class="min-w-[56%] shrink-0 snap-start p-4 sm:min-w-[40%] lg:min-w-0 lg:p-5">
      <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
        Konektor Aktif
      </div>
      <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
        {{ activeConnectorsCount }}
      </div>
      <div class="mt-1 truncate text-xs text-slate-600">{{ activeConnectorsText }}</div>
    </div>

    <button
      type="button"
      @click="emit('goPayout')"
      class="min-w-[60%] shrink-0 snap-start p-4 text-left transition-colors hover:bg-amber-50/40 sm:min-w-[40%] lg:min-w-0 lg:p-5"
    >
      <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
        Saldo Siap Cair
      </div>
      <div class="mt-1.5 truncate font-mono text-2xl font-extrabold tabular-nums text-amber-700">
        {{ formatCurrency(availableCents, "IDR") }}
      </div>
      <div class="mt-1 text-xs text-slate-600">Settlement &amp; penarikan &rarr;</div>
    </button>
  </div>
</template>
