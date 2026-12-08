<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "../../composables/useI18n";
import { formatCurrency } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import GlobalKpiRail from "./orders/GlobalKpiRail.vue";

const { t } = useI18n();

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
</script>

<template>
  <section class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <!-- 4-Card Bento KPI Grid -->
    <GlobalKpiRail
      :productsCount="products.length"
      :totalActive="totalActive"
      :activeConnectorsCount="activeConnectors.length"
      :activeConnectorsText="activeConnectorsText"
      :availableCents="payoutSummary?.availableCents ?? 0"
      @goPayout="emit('goPayout')"
    />

    <!-- Asymmetric 8/4 Neo-Brutalist Workspace Grid -->
    <div class="grid grid-cols-1 gap-6 p-4 lg:grid-cols-12 lg:p-6">
      <!-- Primary: Products Card Grid (8 cols) -->
      <div class="space-y-4 lg:col-span-8">
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-2.5">
            <h2 class="text-base font-extrabold tracking-tight text-slate-950">
              {{ t("products.workspaceHeading") }}
            </h2>
            <AppBadge tone="warning">{{ products.length }}</AppBadge>
          </div>
          <AppButton size="sm" variant="accent" @click="emit('newProduct')">
            <AppIcon name="plus" :size="14" />
            <span>{{ t("products.addBtn") }}</span>
          </AppButton>
        </div>

        <div
          v-if="loading && products.length === 0"
          class="border-2 border-slate-950 bg-surface p-8 text-center text-xs font-semibold text-slate-600 wa-cta-offset"
        >
          {{ t("products.loadingWorkspace") }}
        </div>
        <div
          v-else-if="products.length === 0"
          class="space-y-3 border-2 border-dashed border-slate-950 bg-surface p-8 text-center"
        >
          <p class="text-sm font-extrabold text-slate-950">{{ t("products.emptyTitle") }}</p>
          <p class="text-xs text-slate-600">{{ t("products.emptyDesc") }}</p>
          <AppButton size="sm" variant="accent" @click="emit('newProduct')">
            <AppIcon name="plus" :size="14" />
            <span>{{ t("products.createBtn") }}</span>
          </AppButton>
        </div>
        <div v-else class="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <button
            v-for="(p, idx) in products"
            :key="p.id"
            type="button"
            @click="emit('openProduct', p.id)"
            class="group flex flex-col justify-between border-2 border-slate-950 bg-surface p-4 text-left wa-cta-offset transition hover:-translate-y-0.5 hover:bg-amber-50/50"
          >
            <div class="flex w-full items-start justify-between gap-3">
              <div class="flex min-w-0 items-center gap-2.5">
                <span
                  class="flex h-8 w-8 shrink-0 items-center justify-center border-2 border-slate-950 bg-amber-400 font-mono text-xs font-extrabold text-slate-950"
                >
                  {{ idx < 9 ? idx + 1 : "·" }}
                </span>
                <div class="min-w-0">
                  <div class="truncate text-sm font-extrabold text-slate-950">{{ p.name }}</div>
                  <div class="truncate font-mono text-[11px] text-slate-500">{{ p.id }}</div>
                </div>
              </div>
              <AppIcon
                name="arrow-right"
                :size="16"
                class="shrink-0 text-slate-950 transition-transform group-hover:translate-x-0.5"
              />
            </div>

            <div
              class="mt-4 flex w-full items-center justify-between border-t-2 border-slate-950 pt-3"
            >
              <div class="flex items-center gap-2 font-mono text-[11px] font-bold">
                <span
                  class="border border-slate-950 bg-slate-100 px-1.5 py-0.5 uppercase text-slate-800"
                >
                  {{ p.appType }}
                </span>
                <span class="text-emerald-700">{{ activeCount(p.id) }} aktif</span>
              </div>
              <span class="font-mono text-xs font-extrabold tabular-nums text-slate-950">
                {{ formatCurrency(p.priceCents ?? 299000, p.currency || "IDR") }}
              </span>
            </div>
          </button>
        </div>
      </div>

      <!-- Secondary: Recent Activity Rail (4 cols) -->
      <div class="flex flex-col border-2 border-slate-950 bg-surface wa-cta-offset lg:col-span-4">
        <div
          class="flex h-11 items-center justify-between gap-2 border-b-2 border-slate-950 bg-slate-50 px-4"
        >
          <div class="flex items-center gap-2">
            <h2 class="text-xs font-extrabold uppercase tracking-wider text-slate-950">
              {{ t("products.licenseFeed") }}
            </h2>
            <AppBadge>{{ licenses.length }}</AppBadge>
          </div>
          <button
            type="button"
            @click="emit('goOrders')"
            class="inline-flex min-h-[36px] items-center gap-1 font-mono text-[11px] font-bold text-slate-950 underline decoration-amber-500 decoration-2 underline-offset-4 hover:text-amber-700"
          >
            <span>{{ t("common.all") }}</span>
            <AppIcon name="arrow-right" :size="12" />
          </button>
        </div>

        <div v-if="loading && licenses.length === 0" class="p-6 text-center text-xs text-slate-600">
          {{ t("products.loadingLicenses") }}
        </div>
        <div v-else-if="recentLicenses.length === 0" class="p-6 text-center text-xs text-slate-600">
          <p class="font-bold text-slate-950">{{ t("products.emptyLicensesTitle") }}</p>
          <p class="mt-1">{{ t("products.emptyLicensesDesc") }}</p>
        </div>
        <div v-else class="divide-y divide-slate-200">
          <button
            v-for="l in recentLicenses"
            :key="l.id"
            type="button"
            @click="emit('openProduct', l.appId)"
            class="flex w-full items-center justify-between gap-3 px-4 py-3 text-left transition-colors hover:bg-amber-50/50"
          >
            <div class="min-w-0">
              <div class="truncate text-xs font-bold text-slate-950">{{ l.customerEmail }}</div>
              <div class="mt-0.5 truncate font-mono text-[11px] text-slate-600">
                {{ l.licenseKey }} · {{ productNameById[l.appId] || l.appId }}
              </div>
            </div>
            <AppBadge :tone="l.status === 'ACTIVE' ? 'success' : 'danger'">{{ l.status }}</AppBadge>
          </button>
        </div>
      </div>
    </div>
  </section>
</template>
