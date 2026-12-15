<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../composables/useI18n";
import { apiJson, extractApiError } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";

withDefaults(
  defineProps<{
    meteringMetrics: any[];
    auditLogs: any[];
    section?: "all" | "metering" | "audit";
  }>(),
  { section: "all" }
);

const { t } = useI18n();
const verifyingChain = ref(false);
const chainStatus = ref<{
  valid: boolean;
  checkedEntries: number;
  brokenAtId?: string | null;
} | null>(null);
const chainError = ref("");

async function verifyChain() {
  verifyingChain.value = true;
  chainError.value = "";
  try {
    chainStatus.value = await apiJson("/v1/audit-logs/verify");
  } catch (e: any) {
    chainError.value = extractApiError(e?.message, t("auditMetering.verifyFail"));
  } finally {
    verifyingChain.value = false;
  }
}

function formatTs(raw?: string) {
  if (!raw) return "—";
  try {
    return new Date(raw).toLocaleString("id-ID", { dateStyle: "short", timeStyle: "medium" });
  } catch {
    return raw;
  }
}
</script>

<template>
  <div class="divide-y-2 divide-slate-950 bg-surface">
    <section v-if="section === 'all' || section === 'metering'" class="space-y-4 px-4 py-4 lg:px-6">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h2 class="text-sm font-bold text-slate-950">{{ t("auditMetering.meteringTitle") }}</h2>
        <AppBadge>POST /v1/metering/sync</AppBadge>
      </div>

      <div
        v-if="meteringMetrics.length === 0"
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-5 text-center text-xs text-slate-600"
      >
        <p class="font-semibold text-slate-900">{{ t("auditMetering.meteringEmpty") }}</p>
        <p class="mt-1">{{ t("auditMetering.meteringEmptySub") }}</p>
      </div>
      <div
        v-else
        class="flex snap-x snap-mandatory overflow-x-auto divide-x-2 divide-slate-950 border-y-2 border-slate-950 sm:grid sm:grid-cols-2 lg:grid-cols-4 sm:overflow-visible"
      >
        <div
          v-for="m in meteringMetrics"
          :key="m.metricKey"
          class="min-w-[60%] shrink-0 snap-start p-4 sm:min-w-0"
        >
          <p class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
            {{ m.metricKey }}
          </p>
          <p class="mt-1 font-mono text-2xl font-bold tabular-nums text-slate-950">
            {{ m.totalUsage }}
          </p>
          <p class="mt-0.5 text-xs text-slate-600">{{ m.eventCount }} events</p>
        </div>
      </div>
    </section>

    <section v-if="section === 'all' || section === 'audit'" class="space-y-4 px-4 py-5 lg:px-6">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-sm font-bold text-slate-950">{{ t("auditMetering.auditTitle") }}</h2>
          <p class="text-xs text-slate-600">
            {{ t("auditMetering.auditSub") }}
          </p>
        </div>
        <AppButton variant="secondary" size="sm" :loading="verifyingChain" @click="verifyChain">
          {{ t("auditMetering.verifyBtn") }}
        </AppButton>
      </div>

      <div
        v-if="chainStatus"
        class="rounded-none border p-3 font-mono text-xs font-semibold"
        :class="
          chainStatus.valid
            ? 'border-emerald-200 bg-emerald-50 text-emerald-800'
            : 'border-rose-200 bg-rose-50 text-rose-800'
        "
      >
        {{
          chainStatus.valid
            ? t("auditMetering.chainValid", { count: chainStatus.checkedEntries })
            : t("auditMetering.chainBroken", { id: chainStatus.brokenAtId ?? "-" })
        }}
      </div>
      <div
        v-if="chainError"
        role="alert"
        class="rounded-none border border-rose-200 bg-rose-50 p-3 text-xs text-rose-700"
      >
        {{ chainError }}
      </div>

      <p v-if="auditLogs.length === 0" class="text-xs text-slate-600">
        {{ t("auditMetering.auditEmpty") }}
      </p>
      <div v-else class="overflow-x-auto border-2 border-slate-950">
        <table class="w-full min-w-[600px] text-left text-xs">
          <thead
            class="border-b-2 border-slate-950 bg-slate-100 font-mono text-[11px] font-extrabold uppercase text-slate-950"
          >
            <tr>
              <th class="px-3 py-2.5">{{ t("auditMetering.colTime") }}</th>
              <th class="px-3 py-2.5">Action</th>
              <th class="px-3 py-2.5">Actor</th>
              <th class="px-3 py-2.5">Resource</th>
              <th class="px-3 py-2.5">Entry Hash</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200">
            <tr v-for="log in auditLogs" :key="log.id">
              <td class="whitespace-nowrap px-3 py-2.5 font-mono text-[11px] text-slate-600">
                {{ formatTs(log.createdAt) }}
              </td>
              <td class="px-3 py-2.5 font-semibold text-slate-950">{{ log.action }}</td>
              <td class="px-3 py-2.5 text-slate-600">{{ log.actorType }}:{{ log.actorId }}</td>
              <td class="px-3 py-2.5 font-mono text-slate-700">{{ log.resourceId }}</td>
              <td class="px-3 py-2.5 font-mono text-[11px] text-slate-600">
                {{ log.entryHash ? `${log.entryHash.slice(0, 16)}...` : "—" }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  </div>
</template>
