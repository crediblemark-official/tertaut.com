<script setup lang="ts">
import AppIcon from "../AppIcon.vue";
import { formatCurrency } from "../../lib/api";

const props = defineProps<{
  products: any[];
  licenses: any[];
  connectors: any[];
  loading: boolean;
  engineHealth?: { ok: boolean; version?: string; sandboxMode?: boolean } | null;
}>();

const emit = defineEmits<{
  openProduct: [id: string];
  newProduct: [];
}>();

function activeCount(pid: string) {
  return props.licenses.filter((l) => l.appId === pid && l.status === "ACTIVE").length;
}

const totalActive = () => props.licenses.filter((l) => l.status === "ACTIVE").length;
const activeConnectors = () => props.connectors.filter((c) => c.enabled);
const activeConnectorsText = () =>
  activeConnectors()
    .map((c) => c.provider)
    .join(", ") || "—";
</script>

<template>
  <section class="space-y-7">
    <div
      class="flex flex-col justify-between gap-2 border-b border-zinc-900/15 pb-4 sm:flex-row sm:items-end"
    >
      <div>
        <h1 class="text-lg font-bold tracking-tight text-zinc-950">Produk Anda</h1>
        <p class="mt-0.5 text-xs text-zinc-600">
          Klik baris atau tekan angka
          <kbd
            class="border border-zinc-950 bg-amber-100 px-1 py-0.5 font-mono text-[10px] font-bold"
            >1</kbd
          >–<kbd
            class="border border-zinc-950 bg-amber-100 px-1 py-0.5 font-mono text-[10px] font-bold"
            >9</kbd
          >
          untuk membuka workspace produk.
        </p>
      </div>
      <div class="flex flex-wrap items-center gap-2 text-xs text-zinc-600">
        <span v-if="engineHealth?.sandboxMode" class="brutal-badge-sandbox">SANDBOX</span>
        <span
          class="inline-flex items-center gap-1.5 border border-zinc-950 bg-white px-2.5 py-1 font-mono text-[11px] font-semibold text-zinc-950 shadow-[2px_2px_0_#09090b]"
        >
          <span
            class="h-2 w-2 rounded-full"
            :class="engineHealth?.ok ? 'bg-emerald-500' : 'bg-amber-500'"
          ></span>
          {{
            engineHealth?.ok ? `Rust Engine v${engineHealth.version || "3"}` : "Memeriksa Engine..."
          }}
        </span>
      </div>
    </div>

    <!-- Hairline Summary Strip with Neobrutalism accents -->
    <div
      class="grid grid-cols-1 divide-y divide-zinc-900/15 border-2 border-zinc-950 bg-white shadow-[3px_3px_0_#09090b] sm:grid-cols-3 sm:divide-x sm:divide-y-0"
    >
      <div class="p-4 sm:p-5">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
          Total Produk
        </div>
        <div class="mt-1 text-2xl font-bold tabular-nums text-zinc-950">
          {{ products.length }}
        </div>
        <div class="mt-0.5 text-[11px] text-zinc-500">Ed25519 keypair per produk</div>
      </div>
      <div class="p-4 sm:p-5">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
          Total Lisensi Aktif
        </div>
        <div class="mt-1 text-2xl font-bold tabular-nums text-zinc-950">{{ totalActive() }}</div>
        <div class="mt-0.5 text-[11px] font-medium text-emerald-700">Ed25519 offline-ready</div>
      </div>
      <div class="p-4 sm:p-5">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
          Konektor Aktif
        </div>
        <div class="mt-1 text-2xl font-bold tabular-nums text-zinc-950">
          {{ activeConnectors().length }}
        </div>
        <div class="mt-0.5 text-[11px] capitalize text-zinc-500">{{ activeConnectorsText() }}</div>
      </div>
    </div>

    <div v-if="loading && products.length === 0" class="py-10 text-center text-xs text-zinc-500">
      Memuat produk...
    </div>

    <div v-else-if="products.length === 0" class="brutal-card border-dashed py-12 text-center">
      <p class="text-sm font-bold text-zinc-950">Belum ada produk terdaftar.</p>
      <p class="mt-1 text-xs text-zinc-600">
        Buat produk pertama Anda untuk mendapatkan Ed25519 key dan menerbitkan lisensi.
      </p>
      <button @click="emit('newProduct')" class="brutal-btn mt-4">
        <AppIcon name="plus" :size="14" />
        <span>Produk Baru</span>
      </button>
    </div>

    <div
      v-else
      class="overflow-x-auto border-2 border-zinc-950 bg-white shadow-[3px_3px_0_#09090b]"
    >
      <table class="w-full min-w-[640px] border-collapse text-left">
        <thead>
          <tr
            class="border-b border-zinc-900/15 bg-zinc-50 font-mono text-[11px] font-bold uppercase tracking-wider text-zinc-500"
          >
            <th class="w-10 px-3 py-3">#</th>
            <th class="px-3 py-3">Produk</th>
            <th class="px-3 py-3">App ID</th>
            <th class="px-3 py-3">Harga</th>
            <th class="px-3 py-3 text-right">Lisensi</th>
            <th class="px-3 py-3">Tipe</th>
            <th class="px-3 py-3 text-right">Aksi</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-zinc-900/15 text-sm">
          <tr
            v-for="(p, idx) in products"
            :key="p.id"
            tabindex="0"
            role="button"
            @click="emit('openProduct', p.id)"
            @keydown.enter.prevent="emit('openProduct', p.id)"
            @keydown.space.prevent="emit('openProduct', p.id)"
            class="group cursor-pointer transition-colors hover:bg-amber-50/70 focus:bg-amber-50 focus:outline-none"
          >
            <td class="px-3 py-3.5">
              <span
                class="border border-zinc-950 bg-amber-200 px-1.5 py-0.5 font-mono text-[10px] font-bold text-zinc-950"
              >
                {{ idx + 1 }}
              </span>
            </td>
            <td class="px-3 py-3.5 font-semibold text-zinc-950">{{ p.name }}</td>
            <td class="px-3 py-3.5 font-mono text-xs text-zinc-600">{{ p.id }}</td>
            <td class="px-3 py-3.5 font-mono text-xs text-zinc-700">
              {{ formatCurrency(p.priceCents ?? 299000, p.currency || "IDR") }}
            </td>
            <td
              class="px-3 py-3.5 text-right font-mono text-xs font-semibold tabular-nums text-zinc-900"
            >
              {{ activeCount(p.id) }}
            </td>
            <td class="px-3 py-3.5 font-mono text-xs text-zinc-500">{{ p.appType }}</td>
            <td class="px-3 py-3.5 text-right">
              <span
                class="inline-flex items-center gap-1 text-xs font-semibold text-zinc-700 transition-colors group-hover:text-zinc-950"
              >
                <span>Buka</span>
                <AppIcon name="arrow-right" :size="14" />
              </span>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>
