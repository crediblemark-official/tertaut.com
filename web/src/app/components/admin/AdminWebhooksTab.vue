<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";
import { formatTableDate } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";

const { t } = useI18n();

defineProps<{
  deliveries: any[];
  statusFilter: string;
  busyId: string | null;
}>();

const emit = defineEmits<{
  "update:statusFilter": [v: string];
  refresh: [];
  retry: [deliveryId: string];
}>();
</script>

<template>
  <section class="bg-surface">
    <div
      class="flex flex-wrap items-center justify-between gap-3 border-b-2 border-slate-950 bg-surface px-4 py-2.5 lg:px-6"
    >
      <select
        :value="statusFilter"
        @change="emit('update:statusFilter', ($event.target as HTMLSelectElement).value)"
        class="h-9 border-2 border-slate-950 bg-surface px-3 font-mono text-xs font-bold text-slate-950"
      >
        <option value="ALL">{{ t("adminPanels.allStatus") }}</option>
        <option value="FAILED">FAILED</option>
        <option value="PENDING">PENDING</option>
        <option value="DELIVERED">DELIVERED</option>
      </select>
      <button
        type="button"
        @click="emit('refresh')"
        class="inline-flex h-9 items-center border-2 border-slate-950 bg-surface px-3 text-xs font-extrabold text-slate-950 wa-btn-neo hover:bg-slate-50"
      >
        {{ t("adminPanels.reload") }}
      </button>
    </div>

    <div class="overflow-x-auto">
      <table class="w-full border-collapse text-left">
        <thead>
          <tr
            class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase tracking-wider text-slate-600"
          >
            <th class="px-4 lg:px-5">{{ t("adminPanels.colProdEvent") }}</th>
            <th class="px-4 lg:px-5">{{ t("adminPanels.colTargetUrl") }}</th>
            <th class="px-4 lg:px-5">{{ t("adminPanels.colAttempts") }}</th>
            <th class="px-4 lg:px-5">{{ t("adminPanels.colStatus") }}</th>
            <th class="px-4 lg:px-5">{{ t("adminPanels.colDate") }}</th>
            <th class="px-4 text-right lg:px-5">{{ t("adminPanels.colAction") }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 text-xs">
          <tr v-if="deliveries.length === 0">
            <td colspan="6" class="py-10 text-center text-slate-600">
              {{ t("adminPanels.webhooksEmpty") }}
            </td>
          </tr>
          <tr v-for="d in deliveries" :key="d.id" class="h-14 hover:bg-slate-50">
            <td class="px-4 lg:px-5">
              <div class="font-bold text-slate-950">{{ d.productName }} · {{ d.eventType }}</div>
              <div v-if="d.lastError" class="max-w-xs truncate font-mono text-[11px] text-rose-700">
                {{ d.lastError }}
              </div>
            </td>
            <td class="max-w-xs truncate px-4 font-mono text-[11px] text-slate-700 lg:px-5">
              {{ d.targetUrl }}
            </td>
            <td class="px-4 font-mono tabular-nums lg:px-5">
              {{ d.attempts }}x ({{ d.responseCode || "-" }})
            </td>
            <td class="px-4 lg:px-5">
              <AppBadge
                variant="signal"
                :tone="
                  d.status === 'DELIVERED'
                    ? 'success'
                    : d.status === 'FAILED'
                      ? 'danger'
                      : 'warning'
                "
              >
                {{ d.status }}
              </AppBadge>
            </td>
            <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-5">
              {{ formatTableDate(d.createdAt) }}
            </td>
            <td class="px-4 text-right lg:px-5">
              <button
                v-if="d.status !== 'DELIVERED'"
                type="button"
                :disabled="busyId === d.id"
                @click="emit('retry', d.id)"
                class="inline-flex min-h-[36px] items-center whitespace-nowrap border-2 border-slate-950 bg-amber-300 px-2.5 py-1 text-[11px] font-extrabold text-slate-950 hover:bg-amber-200"
              >
                Retry
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>
