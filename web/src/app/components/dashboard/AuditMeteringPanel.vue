<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError } from "../../lib/api";

withDefaults(
  defineProps<{
    meteringMetrics: any[];
    auditLogs: any[];
    section?: "all" | "metering" | "audit";
  }>(),
  { section: "all" }
);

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
    chainError.value = extractApiError(e?.message, "Gagal memverifikasi hash chain");
  } finally {
    verifyingChain.value = false;
  }
}

function formatTs(raw?: string) {
  if (!raw) return "—";
  try {
    return new Date(raw).toLocaleString("id-ID", {
      dateStyle: "short",
      timeStyle: "medium",
    });
  } catch {
    return raw;
  }
}
</script>

<template>
  <div class="space-y-8">
    <section v-if="section === 'all' || section === 'metering'" class="brutal-card p-5">
      <h2 class="text-sm font-bold text-zinc-950">Local-First Usage Metering</h2>
      <p v-if="meteringMetrics.length === 0" class="mt-2 text-xs text-zinc-600">
        Belum ada data pemakaian yang disinkronkan dari SDK untuk produk ini.
      </p>
      <div
        v-else
        class="mt-4 grid divide-y divide-zinc-900/15 border border-zinc-900/20 bg-white sm:grid-cols-3 sm:divide-x sm:divide-y-0"
      >
        <div v-for="m in meteringMetrics" :key="m.metricKey" class="p-4">
          <p class="font-mono text-xs text-zinc-500">{{ m.metricKey }}</p>
          <p class="mt-1 text-2xl font-bold tabular-nums text-zinc-950">{{ m.totalUsage }}</p>
          <p class="text-[11px] text-zinc-500">{{ m.eventCount }} events</p>
        </div>
      </div>
    </section>

    <section v-if="section === 'all' || section === 'audit'" class="brutal-card p-5">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-sm font-bold text-zinc-950">Immutable Audit Logs (BLAKE3 Hash Chain)</h2>
          <p class="text-xs text-zinc-600">
            Catatan aktivitas terikat kriptografis yang dapat diverifikasi integritasnya.
          </p>
        </div>
        <button
          type="button"
          :disabled="verifyingChain"
          @click="verifyChain"
          class="brutal-btn-secondary"
        >
          {{ verifyingChain ? "Memverifikasi..." : "Verifikasi Integritas Chain" }}
        </button>
      </div>

      <div
        v-if="chainStatus"
        class="mt-3 border-2 p-2.5 font-mono text-xs font-semibold"
        :class="
          chainStatus.valid
            ? 'border-zinc-950 bg-emerald-100 text-emerald-950'
            : 'border-rose-600 bg-rose-50 text-rose-900'
        "
      >
        {{
          chainStatus.valid
            ? `VALID — ${chainStatus.checkedEntries} entri terverifikasi tanpa mutasi.`
            : `CHAIN BROKEN pada ID ${chainStatus.brokenAtId}`
        }}
      </div>
      <div
        v-if="chainError"
        class="mt-3 border border-rose-600 bg-rose-50 p-2 text-xs text-rose-700"
      >
        {{ chainError }}
      </div>

      <p v-if="auditLogs.length === 0" class="mt-4 text-xs text-zinc-500">
        Belum ada catatan aktivitas untuk produk ini.
      </p>
      <div v-else class="mt-4 overflow-x-auto border border-zinc-900/20">
        <table class="w-full min-w-[600px] text-left text-xs">
          <thead
            class="border-b border-zinc-900/15 bg-zinc-50 font-mono text-[11px] uppercase text-zinc-500"
          >
            <tr>
              <th class="px-3 py-2.5">Waktu</th>
              <th class="px-3 py-2.5">Action</th>
              <th class="px-3 py-2.5">Actor</th>
              <th class="px-3 py-2.5">Resource</th>
              <th class="px-3 py-2.5">Entry Hash</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-zinc-900/15">
            <tr v-for="log in auditLogs" :key="log.id">
              <td class="whitespace-nowrap px-3 py-2.5 font-mono text-[11px] text-zinc-500">
                {{ formatTs(log.createdAt) }}
              </td>
              <td class="px-3 py-2.5 font-semibold text-zinc-950">{{ log.action }}</td>
              <td class="px-3 py-2.5 text-zinc-600">{{ log.actorType }}:{{ log.actorId }}</td>
              <td class="px-3 py-2.5 font-mono text-zinc-700">{{ log.resourceId }}</td>
              <td class="px-3 py-2.5 font-mono text-[11px] text-zinc-400">
                {{ log.entryHash ? `${log.entryHash.slice(0, 16)}...` : "—" }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  </div>
</template>
