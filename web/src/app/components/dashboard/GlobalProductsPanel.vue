<script setup lang="ts">
import { computed } from "vue";
import { formatCurrency } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import GlobalKpiRail from "./orders/GlobalKpiRail.vue";

const props = defineProps<{
  products: any[];
  licenses: any[];
  connectors: any[];
  loading: boolean;
  engineHealth?: { ok: boolean; version?: string; sandboxMode?: boolean } | null;
  payoutSummary?: { availableCents?: number; pendingSettlementCents?: number } | null;
  userEmail?: string;
}>();

const emit = defineEmits<{
  openProduct: [id: string];
  newProduct: [];
  goOrders: [];
  goPayout: [];
}>();

function activeCount(pid: string) {
  return props.licenses.filter((l) => l.appId === pid && l.status === "ACTIVE").length;
}

const totalActive = computed(() => props.licenses.filter((l) => l.status === "ACTIVE").length);
const activeConnectors = computed(() => props.connectors.filter((c) => c.enabled));
const activeConnectorsText = computed(
  () => activeConnectors.value.map((c) => c.provider).join(", ") || "Belum ada"
);
const recentLicenses = computed(() => props.licenses.slice(0, 6));
const productNameById = computed<Record<string, string>>(() => {
  const map: Record<string, string> = {};
  for (const p of props.products) map[p.id] = p.name;
  return map;
});
const handleLabel = computed(() => {
  const email = (props.userEmail || "").trim();
  return email.includes("@") ? `/@${email.split("@")[0]}` : "/@vendor";
});
</script>

<template>
  <section class="divide-y divide-slate-950 bg-surface">
    <div class="flex flex-wrap items-center justify-between gap-3 bg-slate-50 px-4 py-2.5 lg:px-6">
      <div class="flex flex-wrap items-center gap-2.5">
        <span
          class="inline-flex items-center gap-2 font-mono text-xs font-extrabold text-slate-950"
        >
          <span
            class="h-2 w-2 rounded-full"
            :class="engineHealth?.ok ? 'bg-emerald-600' : 'bg-slate-400'"
          ></span>
          <span>{{ handleLabel }}</span>
        </span>
        <span
          class="border-[1.5px] border-slate-950 bg-surface px-2 py-0.5 font-mono text-[10px] font-bold text-slate-900"
        >
          {{ engineHealth?.ok ? `Rust Engine v${engineHealth.version || "3"}` : "Memeriksa..." }}
        </span>
        <AppBadge v-if="engineHealth?.sandboxMode" tone="warning">MODE TEST</AppBadge>
      </div>

      <div class="hidden items-center gap-3 text-xs font-bold text-slate-700 sm:flex">
        <a
          href="/portal/"
          target="_blank"
          class="inline-flex items-center gap-1 hover:text-slate-950"
        >
          <AppIcon name="globe" :size="13" />
          <span>Customer Portal</span>
        </a>
        <a
          href="/docs/"
          target="_blank"
          class="inline-flex items-center gap-1 hover:text-slate-950"
        >
          <AppIcon name="terminal" :size="13" />
          <span>Docs</span>
        </a>
      </div>
    </div>

    <GlobalKpiRail
      :productsCount="products.length"
      :totalActive="totalActive"
      :activeConnectorsCount="activeConnectors.length"
      :activeConnectorsText="activeConnectorsText"
      :availableCents="payoutSummary?.availableCents ?? 0"
      @goPayout="emit('goPayout')"
    />

    <div
      class="grid grid-cols-1 divide-y divide-slate-950 lg:grid-cols-2 lg:divide-x-2 lg:divide-y-0"
    >
      <div class="flex flex-col">
        <div
          class="flex h-10 items-center justify-between gap-2 border-b border-slate-950 bg-slate-50 px-4 lg:px-6"
        >
          <div class="flex items-center gap-2">
            <h2 class="text-sm font-bold text-slate-950">Pesanan &amp; Lisensi Terbaru</h2>
            <AppBadge>{{ licenses.length }}</AppBadge>
          </div>
          <button
            type="button"
            @click="emit('goOrders')"
            class="inline-flex min-h-[44px] items-center gap-1 text-xs font-semibold text-slate-700 hover:text-slate-950"
          >
            <span>Lihat</span>
            <AppIcon name="arrow-right" :size="13" />
          </button>
        </div>

        <div v-if="loading && licenses.length === 0" class="p-8 text-center text-xs text-slate-600">
          Memuat data lisensi...
        </div>
        <div v-else-if="recentLicenses.length === 0" class="p-8 text-center text-xs text-slate-600">
          <p class="font-semibold text-slate-900">Belum ada pesanan atau lisensi terbit</p>
          <p class="mt-1">Terbitkan lisensi manual atau uji checkout dari workspace produk.</p>
        </div>
        <div v-else class="divide-y divide-slate-200">
          <button
            v-for="l in recentLicenses"
            :key="l.id"
            type="button"
            @click="emit('openProduct', l.appId)"
            class="flex min-h-[68px] w-full items-center justify-between gap-3 px-4 py-3 text-left transition-colors hover:bg-amber-50/40 lg:px-6"
          >
            <div class="min-w-0">
              <div class="truncate text-xs font-bold text-slate-950">{{ l.customerEmail }}</div>
              <div
                class="mt-0.5 flex items-center gap-1.5 overflow-hidden font-mono text-[11px] text-slate-600"
              >
                <span class="shrink-0 font-semibold text-slate-700">{{ l.licenseKey }}</span>
                <span>·</span>
                <span class="truncate">{{ productNameById[l.appId] || l.appId }}</span>
              </div>
            </div>
            <div class="flex shrink-0 flex-col items-end gap-1">
              <span class="font-mono text-[11px] font-semibold text-slate-600">{{
                l.licenseType
              }}</span>
              <AppBadge :tone="l.status === 'ACTIVE' ? 'success' : 'danger'">{{
                l.status
              }}</AppBadge>
            </div>
          </button>
        </div>
      </div>

      <div class="flex flex-col">
        <div
          class="flex h-12 items-center justify-between gap-2 border-b border-slate-200 bg-slate-50 px-4 lg:px-6"
        >
          <div class="flex items-center gap-2">
            <h2 class="text-sm font-bold text-slate-950">Produk &amp; Workspace Aktif</h2>
            <AppBadge>{{ products.length }}</AppBadge>
          </div>
          <button
            type="button"
            @click="emit('newProduct')"
            class="inline-flex min-h-[44px] items-center gap-1 text-xs font-semibold text-amber-700 hover:text-amber-800"
          >
            <span>Tambah</span>
            <AppIcon name="plus" :size="13" />
          </button>
        </div>

        <div v-if="loading && products.length === 0" class="p-8 text-center text-xs text-slate-600">
          Memuat workspace produk...
        </div>
        <div v-else-if="products.length === 0" class="space-y-3 p-8 text-center">
          <p class="text-xs font-semibold text-slate-900">Belum ada produk terdaftar</p>
          <p class="text-xs text-slate-600">
            Buat produk pertama untuk memperoleh App ID &amp; Keypair.
          </p>
          <AppButton size="sm" @click="emit('newProduct')">
            <AppIcon name="plus" :size="14" />
            <span>Buat Produk</span>
          </AppButton>
        </div>
        <div v-else class="divide-y divide-slate-200">
          <button
            v-for="(p, idx) in products"
            :key="p.id"
            type="button"
            @click="emit('openProduct', p.id)"
            class="group flex min-h-[68px] w-full items-center justify-between gap-3 px-4 py-3 text-left transition-colors hover:bg-amber-50/40 lg:px-6"
          >
            <div class="flex min-w-0 items-center gap-3">
              <span
                class="flex h-8 w-8 shrink-0 items-center justify-center rounded-none border-[1.5px] border-slate-950 bg-amber-400 font-mono text-xs font-extrabold text-slate-950"
              >
                {{ idx < 9 ? idx + 1 : "·" }}
              </span>
              <div class="min-w-0">
                <div class="truncate text-xs font-bold text-slate-950">{{ p.name }}</div>
                <div
                  class="mt-0.5 flex items-center gap-1.5 font-mono text-[11px] uppercase text-slate-600"
                >
                  <span>{{ p.appType }}</span>
                  <span>·</span>
                  <span>{{ activeCount(p.id) }} aktif</span>
                </div>
              </div>
            </div>
            <div class="flex shrink-0 items-center gap-2">
              <span class="font-mono text-xs font-bold tabular-nums text-slate-950">
                {{ formatCurrency(p.priceCents ?? 299000, p.currency || "IDR") }}
              </span>
              <AppIcon
                name="arrow-right"
                :size="14"
                class="text-slate-500 transition-transform group-hover:translate-x-0.5 group-hover:text-slate-950"
              />
            </div>
          </button>
        </div>
      </div>
    </div>
  </section>
</template>
