<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";
import { formatCurrency, formatTableDate } from "../../lib/api";
import type { AdminTab } from "../../lib/adminNav";
import AppBadge from "../common/AppBadge.vue";

const { t } = useI18n();

defineProps<{
  activeTab: AdminTab;
  payouts: any[];
  builders: any[];
  auditLogs: any[];
  statusFilter: string;
  busyId: string | null;
  planDrafts: Record<string, string>;
  statusDrafts: Record<string, string>;
}>();

const emit = defineEmits<{
  "update:statusFilter": [v: string];
  refresh: [];
  disburse: [id: string];
  reject: [id: string];
  savePlan: [id: string];
  moderateBuilder: [id: string];
}>();
</script>

<template>
  <section v-if="activeTab === 'payouts'" class="bg-surface">
    <div
      class="flex flex-wrap items-center justify-between gap-3 border-b-2 border-slate-950 bg-surface px-4 py-2.5 lg:px-6"
    >
      <select
        :value="statusFilter"
        @change="emit('update:statusFilter', ($event.target as HTMLSelectElement).value)"
        class="h-9 border-2 border-slate-950 bg-surface px-3 font-mono text-xs font-bold text-slate-950 focus:outline-none"
      >
        <option value="ALL">{{ t("admin.filterAll") }}</option>
        <option value="PENDING">PENDING</option>
        <option value="PROCESSING">PROCESSING</option>
        <option value="PAID">PAID</option>
        <option value="REJECTED">REJECTED</option>
      </select>
      <button
        type="button"
        @click="emit('refresh')"
        class="inline-flex h-9 items-center border-2 border-slate-950 bg-surface px-3 text-xs font-extrabold text-slate-950 wa-btn-neo hover:bg-slate-50"
      >
        {{ t("common.refresh") }}
      </button>
    </div>

    <div class="overflow-x-auto">
      <table class="w-full border-collapse text-left">
        <thead>
          <tr
            class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase tracking-wider text-slate-600"
          >
            <th class="px-4 lg:px-5">{{ t("admin.builderEmail") }}</th>
            <th class="px-4 lg:px-5">{{ t("payout.bankAccount") }}</th>
            <th class="px-4 lg:px-5">{{ t("payout.amount") }}</th>
            <th class="px-4 lg:px-5">{{ t("common.status") }}</th>
            <th class="px-4 lg:px-5">Tanggal</th>
            <th class="px-4 text-right lg:px-5">{{ t("common.actions") }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 text-xs">
          <tr v-if="payouts.length === 0">
            <td colspan="6" class="py-10 text-center text-slate-600">{{ t("common.empty") }}</td>
          </tr>
          <tr v-for="p in payouts" :key="p.id" class="h-12 transition-colors hover:bg-slate-50">
            <td class="px-4 font-mono text-slate-950 lg:px-5">{{ p.builderEmail || p.userId }}</td>
            <td class="px-4 text-slate-700 lg:px-5">
              {{ p.destinationLabel }} ({{ p.destinationType }})
            </td>
            <td class="px-4 font-mono font-bold tabular-nums text-slate-950 lg:px-5">
              {{ formatCurrency(p.amountCents, p.currency) }}
            </td>
            <td class="px-4 lg:px-5">
              <AppBadge>{{ p.status }}</AppBadge>
            </td>
            <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-5">
              {{ formatTableDate(p.createdAt) }}
            </td>
            <td class="space-x-2 px-4 text-right lg:px-5">
              <template v-if="p.status === 'PENDING'">
                <button
                  type="button"
                  :disabled="busyId === p.id"
                  @click="emit('disburse', p.id)"
                  class="inline-flex min-h-[36px] items-center whitespace-nowrap border-2 border-slate-950 bg-amber-400 px-2.5 py-1 text-[11px] font-extrabold text-slate-950 wa-btn-neo hover:bg-amber-300"
                >
                  {{ t("admin.payoutApprove") }}
                </button>
                <button
                  type="button"
                  :disabled="busyId === p.id"
                  @click="emit('reject', p.id)"
                  class="inline-flex min-h-[36px] items-center whitespace-nowrap border-2 border-slate-950 bg-rose-100 px-2.5 py-1 text-[11px] font-extrabold text-rose-900 hover:bg-rose-200"
                >
                  {{ t("admin.payoutReject") }}
                </button>
              </template>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>

  <section v-else-if="activeTab === 'builders'" class="overflow-x-auto bg-surface">
    <table class="w-full border-collapse text-left">
      <thead>
        <tr
          class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase tracking-wider text-slate-600"
        >
          <th class="px-4 lg:px-5">{{ t("admin.builderEmail") }}</th>
          <th class="px-4 lg:px-5">{{ t("admin.builderName") }}</th>
          <th class="px-4 lg:px-5">{{ t("admin.builderProducts") }}</th>
          <th class="px-4 lg:px-5">{{ t("admin.builderActivations") }}</th>
          <th class="px-4 lg:px-5">Status Akun</th>
          <th class="px-4 lg:px-5">{{ t("admin.builderPlan") }}</th>
          <th class="px-4 lg:px-5">Tanggal</th>
          <th class="px-4 text-right lg:px-5">{{ t("common.actions") }}</th>
        </tr>
      </thead>
      <tbody class="divide-y divide-slate-200 text-xs">
        <tr v-if="builders.length === 0">
          <td colspan="8" class="py-10 text-center text-slate-600">{{ t("common.empty") }}</td>
        </tr>
        <tr v-for="b in builders" :key="b.id" class="h-12 transition-colors hover:bg-slate-50">
          <td class="px-4 font-mono text-slate-950 lg:px-5">{{ b.email }}</td>
          <td class="px-4 font-semibold text-slate-900 lg:px-5">{{ b.name }}</td>
          <td class="px-4 font-mono tabular-nums lg:px-5">{{ b.productsCount }}</td>
          <td class="px-4 font-mono tabular-nums lg:px-5">
            {{ b.totalActivations ?? b.activeLicensesCount }} / {{ b.planMaxActivations ?? "∞" }}
          </td>
          <td class="px-4 lg:px-5">
            <select
              v-model="statusDrafts[b.id]"
              :class="
                statusDrafts[b.id] === 'SUSPENDED'
                  ? 'bg-rose-100 text-rose-900'
                  : statusDrafts[b.id] === 'UNDER_REVIEW'
                    ? 'bg-amber-100 text-amber-900'
                    : 'bg-emerald-50 text-emerald-900'
              "
              class="h-8 border-2 border-slate-950 px-2 font-mono text-xs font-bold"
            >
              <option value="ACTIVE">ACTIVE</option>
              <option value="UNDER_REVIEW">UNDER_REVIEW</option>
              <option value="SUSPENDED">SUSPENDED</option>
            </select>
          </td>
          <td class="px-4 lg:px-5">
            <select
              v-model="planDrafts[b.id]"
              class="h-8 border-2 border-slate-950 bg-surface px-2 font-mono text-xs font-bold text-slate-950"
            >
              <option value="free">free</option>
              <option value="starter">starter</option>
              <option value="indie_pro">indie_pro</option>
              <option value="scale">scale</option>
              <option value="enterprise">enterprise</option>
            </select>
          </td>
          <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-5">
            {{ formatTableDate(b.createdAt) }}
          </td>
          <td class="space-x-1.5 px-4 text-right lg:px-5">
            <button
              type="button"
              :disabled="busyId === b.id"
              @click="emit('moderateBuilder', b.id)"
              class="border-2 border-slate-950 bg-surface px-2 py-1 text-[11px] font-bold text-slate-950 hover:bg-slate-100"
            >
              {{ t("adminPanels.saveStatus") }}
            </button>
            <button
              type="button"
              :disabled="busyId === b.id"
              @click="emit('savePlan', b.id)"
              class="border-2 border-slate-950 bg-amber-400 px-2.5 py-1 text-[11px] font-extrabold text-slate-950 wa-btn-neo hover:bg-amber-300"
            >
              {{ t("admin.updatePlan") }}
            </button>
          </td>
        </tr>
      </tbody>
    </table>
  </section>

  <section v-else class="overflow-x-auto bg-surface">
    <table class="w-full border-collapse text-left">
      <thead>
        <tr
          class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase tracking-wider text-slate-600"
        >
          <th class="px-4 lg:px-5">{{ t("admin.auditTime") }}</th>
          <th class="px-4 lg:px-5">{{ t("admin.auditAction") }}</th>
          <th class="px-4 lg:px-5">{{ t("admin.auditActor") }}</th>
          <th class="px-4 lg:px-5">{{ t("admin.auditTarget") }}</th>
        </tr>
      </thead>
      <tbody class="divide-y divide-slate-200 text-xs">
        <tr v-if="auditLogs.length === 0">
          <td colspan="4" class="py-10 text-center text-slate-600">{{ t("common.empty") }}</td>
        </tr>
        <tr v-for="log in auditLogs" :key="log.id" class="h-12 transition-colors hover:bg-slate-50">
          <td class="px-4 font-mono text-slate-600 lg:px-5">
            {{ new Date(log.createdAt).toLocaleString() }}
          </td>
          <td class="px-4 font-mono font-bold text-slate-950 lg:px-5">{{ log.action }}</td>
          <td class="px-4 font-mono text-slate-700 lg:px-5">
            {{ log.actorType }}:{{ log.actorId }}
          </td>
          <td class="px-4 font-mono text-slate-700 lg:px-5">
            {{ log.resourceType }}/{{ log.resourceId }}
          </td>
        </tr>
      </tbody>
    </table>
  </section>
</template>
