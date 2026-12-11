<script setup lang="ts">
import { computed, ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import { copyText } from "../../../lib/api";
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";

const { t } = useI18n();

const props = defineProps<{
  licenses: any[];
  productNameById: Record<string, string>;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  openProduct: [appId: string];
}>();

const orderSearch = ref("");
const modeFilter = ref<"all" | "live" | "test">("all");
type OrderSortKey = "licenseKey" | "customerEmail" | "product" | "source" | "status";
const sortKey = ref<OrderSortKey | null>(null);
const sortDir = ref<"asc" | "desc">("asc");

function toggleSort(key: OrderSortKey) {
  if (sortKey.value !== key) {
    sortKey.value = key;
    sortDir.value = "asc";
  } else if (sortDir.value === "asc") {
    sortDir.value = "desc";
  } else {
    sortKey.value = null;
  }
}

const filteredOrders = computed(() => {
  const q = orderSearch.value.trim().toLowerCase();
  const list = props.licenses.filter((l) => {
    const isTest = (l as any).mode === "test" || String(l.licenseKey || "").startsWith("TT-TEST-");
    if (modeFilter.value === "test" && !isTest) return false;
    if (modeFilter.value === "live" && isTest) return false;
    if (!q) return true;
    return (
      String(l.licenseKey || "")
        .toLowerCase()
        .includes(q) ||
      String(l.customerEmail || "")
        .toLowerCase()
        .includes(q) ||
      String(l.appId || "")
        .toLowerCase()
        .includes(q)
    );
  });
  if (!sortKey.value) return list;
  const key = sortKey.value;
  const dir = sortDir.value === "asc" ? 1 : -1;
  return [...list].sort((a, b) => {
    const val = (item: any) => {
      if (key === "product") return props.productNameById[item.appId] || item.appId || "";
      if (key === "source") return item.importedFrom || item.licenseType || "";
      return item[key] || "";
    };
    return String(val(a)).localeCompare(String(val(b))) * dir;
  });
});

async function copyOrderKey(key: string) {
  if (await copyText(key)) {
    emit("toast", `Kunci ${key} disalin`);
  }
}
</script>

<template>
  <div class="bg-surface">
    <div class="border-b border-slate-950 bg-slate-50 lg:flex lg:items-stretch lg:justify-between">
      <div class="flex flex-wrap items-center gap-3 px-4 py-2 lg:px-5">
        <span class="font-mono text-xs font-extrabold text-slate-950">
          {{ licenses.length }} {{ t("orders.licensesCount") }}
        </span>
        <AppBadge tone="success">
          {{ licenses.filter((l) => l.status === "ACTIVE").length }} {{ t("orders.activeCount") }}
        </AppBadge>
        <div class="inline-flex items-center border-2 border-slate-950 bg-surface p-0.5">
          <button
            v-for="m in [
              { id: 'all', label: t('orders.modeAll'), icon: 'layers' },
              { id: 'live', label: t('orders.modeLive'), icon: 'zap' },
              { id: 'test', label: t('orders.modeTest'), icon: 'terminal' },
            ] as const"
            :key="m.id"
            type="button"
            @click="modeFilter = m.id"
            :class="
              modeFilter === m.id
                ? 'bg-amber-400 font-extrabold text-slate-950'
                : 'font-semibold text-slate-600 hover:text-slate-950'
            "
            class="inline-flex min-h-[36px] items-center gap-1.5 px-2.5 font-mono text-[11px] uppercase transition-colors sm:min-h-[30px]"
          >
            <AppIcon :name="m.icon" :size="13" />
            <span>{{ m.label }}</span>
          </button>
        </div>
      </div>

      <div
        class="flex items-center gap-2 border-t-2 border-slate-950 px-4 lg:w-72 lg:border-l-2 lg:border-t-0 lg:px-5"
      >
        <AppIcon name="search" :size="14" class="shrink-0 text-slate-500" />
        <input
          v-model="orderSearch"
          type="search"
          :aria-label="t('orders.searchPlaceholder')"
          :placeholder="t('orders.searchPlaceholder')"
          class="min-h-[40px] w-full bg-transparent text-xs text-slate-950 placeholder:text-slate-500 focus:outline-none"
        />
      </div>
    </div>

    <div class="overflow-x-auto">
      <table class="w-full border-collapse text-left">
        <thead>
          <tr
            class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
          >
            <th
              v-for="col in [
                { key: 'licenseKey', label: t('orders.colKey'), right: false },
                { key: 'customerEmail', label: t('orders.colEmail'), right: false },
                { key: 'product', label: t('orders.colProduct'), right: false },
                { key: 'source', label: t('orders.colSource'), right: false },
                { key: 'status', label: t('orders.status'), right: true },
              ] as const"
              :key="col.key"
              :aria-sort="
                sortKey === col.key ? (sortDir === 'asc' ? 'ascending' : 'descending') : 'none'
              "
              :class="col.right ? 'text-right' : ''"
              class="px-4 lg:px-5"
            >
              <button
                type="button"
                @click="toggleSort(col.key)"
                :class="col.right ? 'ml-auto' : ''"
                class="inline-flex items-center gap-1 font-mono uppercase tracking-wider hover:text-slate-950"
              >
                <span>{{ col.label }}</span>
                <span
                  class="text-[10px]"
                  :class="sortKey === col.key ? 'text-amber-700' : 'text-slate-400'"
                >
                  {{ sortKey === col.key ? (sortDir === "asc" ? "↑" : "↓") : "↕" }}
                </span>
              </button>
            </th>
            <th class="px-4 text-right lg:px-5">{{ t("orders.colManage") }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 text-xs">
          <tr v-if="filteredOrders.length === 0">
            <td colspan="6" class="py-10 text-center text-slate-600">
              {{ t("orders.emptyFiltered") }}
            </td>
          </tr>
          <tr
            v-for="l in filteredOrders"
            :key="l.id"
            class="h-12 transition-colors hover:bg-slate-50"
          >
            <td class="px-4 font-mono font-semibold text-slate-950 lg:px-5">
              <div class="inline-flex items-center gap-1.5">
                <AppBadge
                  v-if="(l as any).mode === 'test' || l.licenseKey?.startsWith('TT-TEST-')"
                  variant="signal"
                  tone="info"
                >
                  TEST
                </AppBadge>
                <span>{{ l.licenseKey }}</span>
                <button
                  type="button"
                  @click="copyOrderKey(l.licenseKey)"
                  aria-label="Salin kunci lisensi"
                  class="inline-flex min-h-[36px] min-w-[36px] items-center justify-center rounded-none text-slate-500 hover:bg-slate-200 hover:text-slate-950 sm:min-h-[32px] sm:min-w-[32px]"
                >
                  <AppIcon name="copy" :size="13" />
                </button>
              </div>
            </td>
            <td class="max-w-[180px] truncate px-4 text-slate-700 lg:px-5">
              {{ l.customerEmail }}
            </td>
            <td class="px-4 font-medium text-slate-900 lg:px-5">
              {{ productNameById[l.appId] || l.appId }}
            </td>
            <td class="px-4 font-mono text-slate-600 lg:px-5">
              {{ l.importedFrom || l.licenseType }}
            </td>
            <td class="px-4 text-right lg:px-5">
              <AppBadge variant="signal" :tone="l.status === 'ACTIVE' ? 'success' : 'danger'">{{
                l.status
              }}</AppBadge>
            </td>
            <td class="px-4 text-right lg:px-5">
              <button
                type="button"
                @click="emit('openProduct', l.appId)"
                class="min-h-[36px] font-mono text-xs font-bold text-slate-950 underline decoration-amber-500 decoration-2 underline-offset-4 hover:text-amber-700"
              >
                {{ t("orders.manageAction") }} &rarr;
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
