<script setup lang="ts">
defineProps<{
  meteringMetrics: any[];
  auditLogs: any[];
}>();
</script>

<template>
  <div class="space-y-6">
    <div class="rounded-xl border border-slate-200 bg-white p-6">
      <h2 class="text-base font-semibold text-slate-900">Local-First Usage Metering Summary</h2>
      <p v-if="meteringMetrics.length === 0" class="mt-2 text-xs text-slate-500">
        Belum ada data pemakaian yang disinkronkan dari SDK.
      </p>
      <div v-else class="mt-3 grid gap-3 sm:grid-cols-3">
        <div
          v-for="m in meteringMetrics"
          :key="m.metricKey"
          class="rounded-lg border border-slate-200 bg-slate-50 p-3"
        >
          <p class="font-mono text-xs text-slate-500">{{ m.metricKey }}</p>
          <p class="mt-1 text-xl font-bold text-slate-900">{{ m.totalUsage }}</p>
          <p class="text-[11px] text-slate-500">{{ m.eventCount }} events</p>
        </div>
      </div>
    </div>

    <div class="rounded-xl border border-slate-200 bg-white p-6">
      <h2 class="text-base font-semibold text-slate-900">Immutable Audit Logs</h2>
      <div class="mt-3 overflow-x-auto">
        <table class="w-full text-left text-xs">
          <thead>
            <tr class="border-b border-slate-200 text-slate-500">
              <th class="py-2">Action</th>
              <th class="py-2">Actor</th>
              <th class="py-2">Resource</th>
              <th class="py-2">Entry Hash</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="log in auditLogs" :key="log.id" class="border-b border-slate-100">
              <td class="py-2 font-medium text-slate-800">{{ log.action }}</td>
              <td class="py-2 text-slate-600">{{ log.actorType }}:{{ log.actorId }}</td>
              <td class="py-2 font-mono text-slate-600">{{ log.resourceId }}</td>
              <td class="py-2 font-mono text-[11px] text-slate-400">
                {{ log.entryHash.slice(0, 16) }}...
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>
