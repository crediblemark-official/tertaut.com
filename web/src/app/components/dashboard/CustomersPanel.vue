<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useI18n } from "../../composables/useI18n";
import { apiJson, extractApiError, formatTableDate } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import AddCustomerModal from "./AddCustomerModal.vue";
import CustomerDetailPanel from "./customers/CustomerDetailPanel.vue";

const props = defineProps<{
  appId: string;
  openCreateModal?: boolean;
}>();

const { t } = useI18n();
const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  closeCreateModal: [];
}>();

const customers = ref<any[]>([]);
const entitlements = ref<any[]>([]);
const searchQuery = ref("");
const loading = ref(false);
const selectedId = ref<string | null>(null);
const detail = ref<any>(null);
const loadingDetail = ref(false);

const grantEntitlementId = ref("");
const granting = ref(false);

async function loadCustomers() {
  loading.value = true;
  try {
    const q = searchQuery.value.trim() ? `?q=${encodeURIComponent(searchQuery.value.trim())}` : "";
    const [cusRes, entRes] = await Promise.all([
      apiJson(`/v1/products/${encodeURIComponent(props.appId)}/customers${q}`),
      apiJson(`/v1/products/${encodeURIComponent(props.appId)}/entitlements`),
    ]);
    customers.value = cusRes.customers || [];
    entitlements.value = entRes.entitlements || [];
    if (!grantEntitlementId.value && entitlements.value.length > 0) {
      grantEntitlementId.value = entitlements.value[0].id;
    }
  } catch (err) {
    emit("toast", extractApiError(err, t("customers.loadFail")), "error");
  } finally {
    loading.value = false;
  }
}

async function selectCustomer(id: string) {
  selectedId.value = id;
  loadingDetail.value = true;
  try {
    detail.value = await apiJson(
      `/v1/products/${encodeURIComponent(props.appId)}/customers/${encodeURIComponent(id)}`
    );
  } catch (err) {
    emit("toast", extractApiError(err, t("customers.detailFail")), "error");
  } finally {
    loadingDetail.value = false;
  }
}

function toggleCustomer(id: string) {
  if (selectedId.value === id) {
    closeDetail();
    return;
  }
  void selectCustomer(id);
}

function closeDetail() {
  selectedId.value = null;
  detail.value = null;
}

async function onCustomerCreated(id?: string) {
  await loadCustomers();
  if (id) await selectCustomer(id);
}

async function grantEntitlement() {
  if (!selectedId.value || !grantEntitlementId.value) return;
  granting.value = true;
  try {
    await apiJson(
      `/v1/products/${encodeURIComponent(props.appId)}/customers/${encodeURIComponent(selectedId.value)}/entitlements`,
      {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          entitlementId: grantEntitlementId.value,
          sourceType: "manual",
        }),
      }
    );
    emit("toast", t("customers.entGranted"), "success");
    await selectCustomer(selectedId.value);
    await loadCustomers();
  } catch (err) {
    emit("toast", extractApiError(err, t("customers.entGrantFail")), "error");
  } finally {
    granting.value = false;
  }
}

async function revokeEntitlement(entitlementId: string) {
  if (!selectedId.value) return;
  try {
    await apiJson(
      `/v1/products/${encodeURIComponent(props.appId)}/customers/${encodeURIComponent(selectedId.value)}/entitlements/${encodeURIComponent(entitlementId)}`,
      { method: "DELETE" }
    );
    emit("toast", t("customers.entRevoked"), "success");
    await selectCustomer(selectedId.value);
    await loadCustomers();
  } catch (err) {
    emit("toast", extractApiError(err, t("customers.entRevokeFail")), "error");
  }
}

watch(
  () => props.appId,
  () => {
    closeDetail();
    void loadCustomers();
  }
);

onMounted(() => void loadCustomers());
</script>

<template>
  <div class="bg-surface">
    <div class="border-b border-slate-950 bg-slate-50 lg:flex lg:items-stretch lg:justify-between">
      <div class="flex items-center gap-3 px-4 py-2 lg:px-5">
        <span class="font-mono text-xs font-extrabold text-slate-950">
          {{ t("customers.countLabel", { count: customers.length }) }}
        </span>
        <span v-if="loading" class="font-mono text-[11px] text-slate-500">{{
          t("customers.loading")
        }}</span>
      </div>
      <form
        @submit.prevent="loadCustomers"
        class="flex items-center gap-2 border-t-2 border-slate-950 px-4 lg:w-72 lg:border-l-2 lg:border-t-0 lg:px-5"
      >
        <AppIcon name="search" :size="14" class="shrink-0 text-slate-500" />
        <input
          v-model="searchQuery"
          type="text"
          :aria-label="t('customers.filterLabel')"
          :placeholder="t('customers.searchPlaceholder')"
          class="min-h-[40px] w-full bg-transparent text-xs text-slate-950 placeholder:text-slate-500 focus:outline-none"
        />
      </form>
    </div>

    <div
      :class="selectedId ? 'lg:grid-cols-2' : 'lg:grid-cols-1'"
      class="grid grid-cols-1 divide-y divide-slate-950 lg:divide-y-0"
    >
      <div :class="selectedId ? 'lg:border-r-2 lg:border-slate-950' : ''" class="min-w-0">
        <div class="overflow-x-auto">
          <table class="w-full border-collapse text-left">
            <thead>
              <tr
                class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
              >
                <th class="px-4 lg:px-5">{{ t("customers.colCustomer") }}</th>
                <th class="px-4 lg:px-5">{{ t("customers.colAppUserId") }}</th>
                <th class="px-4 lg:px-5">{{ t("customers.colEntitlements") }}</th>
                <th class="px-4 lg:px-5">{{ t("customers.colDate") }}</th>
                <th class="px-4 text-right lg:px-5">{{ t("customers.colLicenses") }}</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-200 text-xs">
              <tr v-if="customers.length === 0">
                <td colspan="5" class="py-10 text-center text-slate-600">
                  {{ t("customers.empty") }}
                </td>
              </tr>
              <tr
                v-for="c in customers"
                :key="c.id"
                tabindex="0"
                role="button"
                @click="toggleCustomer(c.id)"
                @keydown.enter.prevent="toggleCustomer(c.id)"
                :class="selectedId === c.id ? 'bg-amber-50' : 'hover:bg-slate-50'"
                class="h-12 cursor-pointer transition-colors"
              >
                <td class="px-4 lg:px-5">
                  <p class="font-bold text-slate-950">{{ c.email }}</p>
                  <p v-if="c.name" class="text-[11px] text-slate-500">{{ c.name }}</p>
                </td>
                <td class="max-w-[180px] truncate px-4 font-mono text-slate-600 lg:px-5">
                  {{ c.externalUserId || c.id }}
                </td>
                <td class="px-4 lg:px-5">
                  <AppBadge tone="warning">{{ c.activeEntitlements }} Ent</AppBadge>
                </td>
                <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-5">
                  {{ formatTableDate(c.createdAt) }}
                </td>
                <td class="px-4 text-right lg:px-5">
                  <AppBadge tone="neutral">{{ c.licensesCount }} Key</AppBadge>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <CustomerDetailPanel
        v-if="selectedId"
        :detail="detail"
        :loading="loadingDetail"
        :entitlements="entitlements"
        v-model:grantEntitlementId="grantEntitlementId"
        :granting="granting"
        @grant="grantEntitlement"
        @revoke="revokeEntitlement"
        @close="closeDetail"
      />
    </div>

    <AddCustomerModal
      :open="Boolean(openCreateModal)"
      :appId="appId"
      @close="emit('closeCreateModal')"
      @created="onCustomerCreated"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </div>
</template>
