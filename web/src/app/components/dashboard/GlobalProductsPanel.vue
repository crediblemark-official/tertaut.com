<script setup lang="ts">
import AppIcon from "../AppIcon.vue";

const props = defineProps<{
  products: any[];
  licenses: any[];
  connectors: any[];
  loading: boolean;
}>();

const emit = defineEmits<{
  openProduct: [id: string];
  newProduct: [];
}>();

function activeCount(pid: string) {
  return props.licenses.filter((l) => l.appId === pid && l.status === "ACTIVE").length;
}

const totalActive = () => props.licenses.filter((l) => l.status === "ACTIVE").length;
const activeConnectorsText = () =>
  props.connectors
    .filter((c) => c.enabled)
    .map((c) => c.provider)
    .join(", ") || "—";
</script>

<template>
  <section class="space-y-7">
    <div
      class="flex flex-col justify-between gap-2 border-b border-zinc-200 pb-4 sm:flex-row sm:items-end"
    >
      <div>
        <h1 class="text-lg font-semibold tracking-tight text-zinc-950">Produk Anda</h1>
        <p class="mt-0.5 text-xs text-zinc-500">
          Klik baris atau tekan angka
          <kbd class="rounded border border-zinc-200 bg-zinc-50 px-1 py-0.5 font-mono text-[10px]"
            >1</kbd
          >–<kbd class="rounded border border-zinc-200 bg-zinc-50 px-1 py-0.5 font-mono text-[10px]"
            >9</kbd
          >
          untuk membuka workspace produk.
        </p>
      </div>
      <div class="text-xs text-zinc-500">
        Status sistem:
        <span class="inline-flex items-center gap-1.5 font-medium text-zinc-900">
          <span class="h-1.5 w-1.5 rounded-full bg-emerald-500"></span>
          Rust Engine Active
        </span>
      </div>
    </div>

    <!-- Hairline Summary Strip -->
    <div
      class="grid grid-cols-1 divide-y divide-zinc-200 border-b border-zinc-200 pb-5 sm:grid-cols-3 sm:divide-x sm:divide-y-0"
    >
      <div class="pb-3 sm:pb-0 sm:pr-6">
        <div class="text-[11px] font-medium uppercase tracking-wider text-zinc-400">
          Total Produk
        </div>
        <div class="mt-1 text-xl font-semibold tabular-nums text-zinc-950">
          {{ products.length }}
        </div>
        <div class="mt-0.5 text-[11px] text-zinc-500">Ed25519 keypair per produk</div>
      </div>
      <div class="py-3 sm:px-6 sm:py-0">
        <div class="text-[11px] font-medium uppercase tracking-wider text-zinc-400">
          Total Lisensi Aktif
        </div>
        <div class="mt-1 text-xl font-semibold tabular-nums text-zinc-950">{{ totalActive() }}</div>
        <div class="mt-0.5 text-[11px] text-emerald-700">Ed25519 offline-ready</div>
      </div>
      <div class="pt-3 sm:pl-6 sm:pt-0">
        <div class="text-[11px] font-medium uppercase tracking-wider text-zinc-400">
          Konektor MoR
        </div>
        <div class="mt-1 text-xl font-semibold tabular-nums text-zinc-950">
          {{ connectors.length }}
        </div>
        <div class="mt-0.5 text-[11px] capitalize text-zinc-500">{{ activeConnectorsText() }}</div>
      </div>
    </div>

    <div v-if="loading && products.length === 0" class="py-10 text-center text-xs text-zinc-400">
      Memuat produk...
    </div>

    <div
      v-else-if="products.length === 0"
      class="rounded border border-dashed border-zinc-300 py-10 text-center"
    >
      <p class="text-sm font-medium text-zinc-900">Belum ada produk terdaftar.</p>
      <p class="mt-1 text-xs text-zinc-500">
        Buat produk pertama Anda untuk mendapatkan Ed25519 key dan menerbitkan lisensi.
      </p>
      <button
        @click="emit('newProduct')"
        class="mt-4 inline-flex items-center gap-1.5 rounded bg-zinc-950 px-3.5 py-2 text-xs font-medium text-white hover:bg-zinc-800"
      >
        <AppIcon name="plus" :size="14" />
        <span>Produk Baru</span>
      </button>
    </div>

    <div v-else class="overflow-x-auto">
      <table class="w-full min-w-[600px] border-collapse text-left">
        <thead>
          <tr
            class="border-b border-zinc-200 text-[11px] font-medium uppercase tracking-wider text-zinc-400"
          >
            <th class="w-8 py-2.5 pr-3">#</th>
            <th class="px-3 py-2.5">Produk</th>
            <th class="px-3 py-2.5">App ID</th>
            <th class="px-3 py-2.5 text-right">Lisensi</th>
            <th class="px-3 py-2.5">Tipe</th>
            <th class="py-2.5 pl-3 text-right">Aksi</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-zinc-200 text-sm">
          <tr
            v-for="(p, idx) in products"
            :key="p.id"
            @click="emit('openProduct', p.id)"
            class="group cursor-pointer transition-colors hover:bg-zinc-50/90"
          >
            <td class="py-3.5 pr-3">
              <span
                class="rounded border border-zinc-200 bg-zinc-50 px-1.5 py-0.5 font-mono text-[10px] text-zinc-500"
              >
                {{ idx + 1 }}
              </span>
            </td>
            <td class="px-3 py-3.5 font-medium text-zinc-950">{{ p.name }}</td>
            <td class="px-3 py-3.5 font-mono text-xs text-zinc-500">{{ p.id }}</td>
            <td class="px-3 py-3.5 text-right font-mono text-xs tabular-nums text-zinc-800">
              {{ activeCount(p.id) }}
            </td>
            <td class="px-3 py-3.5 font-mono text-xs text-zinc-500">{{ p.appType }}</td>
            <td class="py-3.5 pl-3 text-right">
              <span
                class="inline-flex items-center gap-1 text-xs font-medium text-zinc-500 transition-colors group-hover:text-zinc-950"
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
