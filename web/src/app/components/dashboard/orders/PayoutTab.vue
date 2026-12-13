<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import { formatCurrency, formatTableDate } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import RequestPayoutSheet from "./RequestPayoutSheet.vue";

const { t } = useI18n();
const showModal = ref(false);

const props = defineProps<{
  ledgerEntries?: any[];
  payoutSummary?: any;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  planUpdated: [];
}>();
</script>

<template>
  <section class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <!-- 3-Card Neo-Brutalist KPI Grid -->
    <div
      class="flex snap-x snap-mandatory scroll-pl-4 gap-3.5 overflow-x-auto p-4 sm:grid sm:grid-cols-2 sm:overflow-visible lg:grid-cols-4 lg:p-6"
    >
      <div
        class="min-w-[78%] shrink-0 snap-start border-2 border-slate-950 bg-amber-300 p-4 wa-cta-offset sm:min-w-0"
      >
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950">
          {{ t("payout.availableSaldo") }}
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ formatCurrency(props.payoutSummary?.availableCents ?? 0, "IDR") }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] font-bold text-slate-900">
          {{ t("payout.readySub") }}
        </div>
      </div>
      <div
        class="min-w-[78%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
      >
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          {{ t("payout.heldSaldo") }} (24h)
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ formatCurrency(props.payoutSummary?.pendingSettlementCents ?? 0, "IDR") }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] text-slate-600">{{ t("payout.clearingSub") }}</div>
      </div>
      <div
        class="min-w-[78%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
      >
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Total Dicairkan
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ formatCurrency(props.payoutSummary?.withdrawnCents ?? 0, "IDR") }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] text-slate-600">Akumulasi payout</div>
      </div>
      <div
        class="min-w-[78%] shrink-0 snap-start border-2 border-slate-950 bg-surface p-4 wa-cta-offset sm:min-w-0"
      >
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          Entri Ledger
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ (ledgerEntries || []).length }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] text-slate-600">
          {{ (props.payoutSummary?.payouts || []).length }} pengajuan payout
        </div>
      </div>
    </div>

    <!-- Full-Width Toolbar + Tables -->
    <div class="bg-surface">
      <div
        class="flex flex-nowrap items-center justify-between gap-2 overflow-x-auto whitespace-nowrap border-b border-slate-950 bg-slate-50 px-4 py-2 lg:px-6"
      >
        <span class="truncate font-mono text-xs font-extrabold uppercase text-slate-950">
          {{ t("payout.ledgerTitle") }} ({{ (ledgerEntries || []).length }})
        </span>
        <AppButton size="sm" variant="accent" class="shrink-0" @click="showModal = true"
          >+ {{ t("payout.requestBtn") }}</AppButton
        >
      </div>

      <div
        v-if="(props.payoutSummary?.payouts || []).length > 0"
        class="border-b-2 border-slate-950"
      >
        <div
          class="bg-slate-50 px-4 py-2 font-mono text-[11px] font-bold uppercase text-slate-700 lg:px-6"
        >
          {{ t("payout.historyTitle") }} ({{ props.payoutSummary.payouts.length }})
        </div>
        <div class="overflow-x-auto">
          <table class="w-full border-collapse text-left">
            <thead>
              <tr
                class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
              >
                <th class="px-4 lg:px-6">Jalur</th>
                <th class="px-4 lg:px-6">Tujuan</th>
                <th class="px-4 lg:px-6">Nominal</th>
                <th class="px-4 lg:px-6">Tanggal</th>
                <th class="px-4 text-right lg:px-6">Status</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-200 text-xs">
              <tr
                v-for="p in props.payoutSummary.payouts"
                :key="p.id"
                class="h-12 hover:bg-slate-50"
              >
                <td class="px-4 font-mono uppercase lg:px-6">{{ p.destinationType }}</td>
                <td class="px-4 lg:px-6">{{ p.destinationLabel }}</td>
                <td class="px-4 font-mono font-semibold lg:px-6">
                  {{ formatCurrency(p.amountCents, p.currency) }}
                </td>
                <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-6">
                  {{ formatTableDate(p.createdAt) }}
                </td>
                <td class="px-4 text-right font-mono font-bold text-amber-700 lg:px-6">
                  {{ p.status }}
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <div class="overflow-x-auto">
        <table class="w-full border-collapse text-left">
          <thead>
            <tr
              class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
            >
              <th class="px-4 lg:px-6">Provider</th>
              <th class="px-4 lg:px-6">Produk</th>
              <th class="px-4 lg:px-6">Email</th>
              <th class="px-4 lg:px-6">Tanggal</th>
              <th class="px-4 text-right lg:px-6">Net</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200 text-xs">
            <tr v-if="!ledgerEntries || ledgerEntries.length === 0">
              <td colspan="5" class="py-10 text-center text-slate-600">
                Belum ada entri settlement dari webhook pembayaran.
              </td>
            </tr>
            <tr v-for="e in ledgerEntries" :key="e.id" class="h-12 hover:bg-slate-50">
              <td class="px-4 font-mono font-bold uppercase text-slate-950 lg:px-6">
                {{ e.provider }}
              </td>
              <td class="px-4 text-slate-700 lg:px-6">{{ e.productName || e.appId }}</td>
              <td class="px-4 text-slate-600 lg:px-6">{{ e.customerEmail || "—" }}</td>
              <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-6">
                {{ formatTableDate(e.createdAt) }}
              </td>
              <td
                class="px-4 text-right font-mono font-semibold tabular-nums lg:px-6"
                :class="e.netAmountCents < 0 ? 'text-rose-700' : 'text-emerald-700'"
              >
                {{ formatCurrency(e.netAmountCents, e.currency) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <RequestPayoutSheet
      :open="showModal"
      :availableCents="Number(props.payoutSummary?.availableCents ?? 0)"
      @close="showModal = false"
      @submitted="emit('planUpdated')"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </section>
</template>
