<script setup lang="ts">
defineProps<{
  meteringMetrics: any[];
  auditLogs: any[];
}>();
</script>

<template>
  <div class="divide-y divide-slate-200">
    <section class="pb-8">
      <h2 class="text-sm font-semibold text-slate-900">Local-First Usage Metering</h2>
      <p v-if="meteringMetrics.length === 0" class="mt-2 text-xs text-slate-500">
        Belum ada data pemakaian yang disinkronkan dari SDK.
      </p>
      <div
        v-else
        class="mt-4 grid divide-y divide-slate-200 rounded-lg border border-slate-200 bg-white sm:grid-cols-3 sm:divide-x sm:divide-y-0"
      >
        <div v-for="m in meteringMetrics" :key="m.metricKey" class="p-4">
          <p class="font-mono text-xs text-slate-500">{{ m.metricKey }}</p>
          <p class="mt-1 text-2xl font-bold text-slate-900">{{ m.totalUsage }}</p>
          <p class="text-[11px] text-slate-500">{{ m.eventCount }} events</p>
        </div>
      </div>
    </section>

    <section class="pt-8">
      <h2 class="text-sm font-semibold text-slate-900">Immutable Audit Logs</h2>
      <p v-if="auditLogs.length === 0" class="mt-2 text-xs text-slate-500">
        Belum ada catatan aktivitas.
      </p>
      <div v-else class="mt-4 overflow-x-auto rounded-lg border border-slate-200 bg-white">
        <table class="w-full text-left text-xs">
          <thead class="border-b border-slate-200 bg-slate-50 text-slate-500">
            <tr>
              <th class="px-4 py-3 font-medium">Action</th>
              <th class="px-4 py-3 font-medium">Actor</th>
              <th class="px-4 py-3 font-medium">Resource</th>
              <th class="px-4 py-3 font-medium">Entry Hash</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100">
            <tr v-for="log in auditLogs" :key="log.id">
              <td class="px-4 py-3 font-medium text-slate-900">{{ log.action }}</td>
              <td class="px-4 py-3 text-slate-600">{{ log.actorType }}:{{ log.actorId }}</td>
              <td class="px-4 py-3 font-mono text-slate-600">{{ log.resourceId }}</td>
              <td class="px-4 py-3 font-mono text-[11px] text-slate-400">
                {{ log.entryHash.slice(0, 16) }}...
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  </div>
</template>
