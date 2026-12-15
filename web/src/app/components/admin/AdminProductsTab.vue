<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";
import { formatTableDate } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";

const { t } = useI18n();

defineProps<{
  products: any[];
  busyId: string | null;
}>();

const emit = defineEmits<{
  refresh: [];
  moderate: [appId: string, nextStatus: "ACTIVE" | "SUSPENDED"];
}>();
</script>

<template>
  <section class="bg-surface">
    <div
      class="flex items-center justify-between gap-3 border-b-2 border-slate-950 bg-surface px-4 py-2.5 lg:px-6"
    >
      <span class="font-mono text-xs font-extrabold uppercase text-slate-950">
        {{ t("adminPanels.productsCount", { count: products.length }) }}
      </span>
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
            <th class="px-4 lg:px-5">{{ t("adminPanels.colProductAppId") }}</th>
            <th class="px-4 lg:px-5">{{ t("adminPanels.colVendor") }}</th>
            <th class="px-4 lg:px-5">{{ t("adminPanels.colModeTrack") }}</th>
            <th class="px-4 lg:px-5">{{ t("adminPanels.colLicenses") }}</th>
            <th class="px-4 lg:px-5">{{ t("adminPanels.colStatus") }}</th>
            <th class="px-4 lg:px-5">{{ t("adminPanels.colDate") }}</th>
            <th class="px-4 text-right lg:px-5">{{ t("adminPanels.colModeration") }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 text-xs">
          <tr v-if="products.length === 0">
            <td colspan="7" class="py-10 text-center text-slate-600">
              {{ t("adminPanels.productsEmpty") }}
            </td>
          </tr>
          <tr v-for="p in products" :key="p.id" class="h-14 hover:bg-slate-50">
            <td class="px-4 lg:px-5">
              <div class="font-bold text-slate-950">{{ p.name }}</div>
              <div class="font-mono text-[11px] text-slate-500">{{ p.id }} · {{ p.slug }}</div>
            </td>
            <td class="px-4 font-mono text-slate-700 lg:px-5">{{ p.builderEmail }}</td>
            <td class="px-4 font-mono text-[11px] text-slate-700 lg:px-5">
              {{ p.productMode }} · {{ p.billingTrack }}
            </td>
            <td class="px-4 font-mono tabular-nums lg:px-5">{{ p.licensesCount }}</td>
            <td class="px-4 lg:px-5">
              <AppBadge variant="signal" :tone="p.status === 'SUSPENDED' ? 'danger' : 'success'">
                {{ p.status || "ACTIVE" }}
              </AppBadge>
            </td>
            <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-5">
              {{ formatTableDate(p.createdAt) }}
            </td>
            <td class="px-4 text-right lg:px-5">
              <button
                v-if="p.status !== 'SUSPENDED'"
                type="button"
                :disabled="busyId === p.id"
                @click="emit('moderate', p.id, 'SUSPENDED')"
                class="inline-flex min-h-[36px] items-center whitespace-nowrap border-2 border-slate-950 bg-rose-50 px-2.5 py-1 text-[11px] font-extrabold text-rose-800 hover:bg-rose-100"
              >
                {{ t("adminPanels.suspendProduct") }}
              </button>
              <button
                v-else
                type="button"
                :disabled="busyId === p.id"
                @click="emit('moderate', p.id, 'ACTIVE')"
                class="inline-flex min-h-[36px] items-center whitespace-nowrap border-2 border-slate-950 bg-emerald-100 px-2.5 py-1 text-[11px] font-extrabold text-emerald-950 hover:bg-emerald-200"
              >
                {{ t("adminPanels.activate") }}
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>
