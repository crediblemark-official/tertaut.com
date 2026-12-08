<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";
import CustomerDetailPanel from "./customers/CustomerDetailPanel.vue";

const props = defineProps<{
  appId: string;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
}>();

const customers = ref<any[]>([]);
const entitlements = ref<any[]>([]);
const searchQuery = ref("");
const loading = ref(false);
const selectedId = ref<string | null>(null);
const detail = ref<any>(null);
const loadingDetail = ref(false);

const newEmail = ref("");
const newExternalId = ref("");
const newName = ref("");
const creating = ref(false);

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
    if (customers.value.length > 0 && !selectedId.value) {
      await selectCustomer(customers.value[0].id);
    }
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal memuat daftar customer"), "error");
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
    emit("toast", extractApiError(err, "Gagal memuat detail customer"), "error");
  } finally {
    loadingDetail.value = false;
  }
}

async function createCustomer() {
  if (!newEmail.value.trim()) return;
  creating.value = true;
  try {
    const created = await apiJson(`/v1/products/${encodeURIComponent(props.appId)}/customers`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        email: newEmail.value.trim(),
        externalUserId: newExternalId.value.trim() || null,
        name: newName.value.trim() || null,
      }),
    });
    newEmail.value = "";
    newExternalId.value = "";
    newName.value = "";
    emit("toast", "Customer tersimpan", "success");
    await loadCustomers();
    if (created?.id) await selectCustomer(created.id);
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal menyimpan customer"), "error");
  } finally {
    creating.value = false;
  }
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
    emit("toast", "Entitlement diberikan ke customer", "success");
    await selectCustomer(selectedId.value);
    await loadCustomers();
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal memberikan entitlement"), "error");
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
    emit("toast", "Entitlement dicabut", "success");
    await selectCustomer(selectedId.value);
    await loadCustomers();
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal mencabut entitlement"), "error");
  }
}

watch(
  () => props.appId,
  () => {
    selectedId.value = null;
    detail.value = null;
    void loadCustomers();
  }
);

onMounted(() => {
  void loadCustomers();
});
</script>

<template>
  <div class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <div class="flex flex-wrap items-end justify-between gap-4 px-4 py-5 lg:px-6">
      <div>
        <h2 class="text-sm font-bold text-slate-950">Customers 360</h2>
        <p class="mt-0.5 text-xs text-slate-500">
          Profil terpadu per email customer: entitlement aktif, saldo kredit, dan lisensi terikat.
        </p>
      </div>
      <form @submit.prevent="loadCustomers" class="flex items-center gap-2">
        <AppInput
          id="cus-search"
          v-model="searchQuery"
          placeholder="Cari email / app_user_id..."
          class="w-60"
        />
        <AppButton type="submit" variant="secondary" size="sm" :loading="loading">Cari</AppButton>
      </form>
    </div>

    <form
      @submit.prevent="createCustomer"
      class="grid grid-cols-1 gap-3 bg-slate-50/60 px-4 py-4 md:grid-cols-4 lg:px-6"
    >
      <AppInput
        id="cus-email"
        v-model="newEmail"
        type="email"
        label="Email Customer (Primary)"
        placeholder="budi@acme.id"
        required
      />
      <AppInput
        id="cus-ext"
        v-model="newExternalId"
        label="App User ID (Opsional)"
        placeholder="usr_9921"
        mono
      />
      <AppInput
        id="cus-name"
        v-model="newName"
        label="Nama (Opsional)"
        placeholder="Budi Santoso"
      />
      <div class="flex items-end">
        <AppButton type="submit" variant="accent" size="sm" :loading="creating" class="w-full">
          + Tambah Customer
        </AppButton>
      </div>
    </form>

    <div class="grid grid-cols-1 gap-6 p-4 lg:grid-cols-12 lg:p-6">
      <div
        class="divide-y divide-slate-200 border-2 border-slate-950 bg-surface wa-cta-offset lg:col-span-5"
      >
        <div v-if="customers.length === 0" class="p-6 text-xs text-slate-500">
          Belum ada customer. Tambahkan manual atau hubungkan checkout/webhook.
        </div>
        <button
          v-for="c in customers"
          :key="c.id"
          type="button"
          @click="selectCustomer(c.id)"
          :class="[
            'flex w-full items-center justify-between px-4 py-3.5 text-left transition-colors lg:px-6',
            selectedId === c.id ? 'bg-amber-50/70' : 'hover:bg-slate-50',
          ]"
        >
          <div class="min-w-0">
            <p class="truncate text-xs font-bold text-slate-950">{{ c.email }}</p>
            <p class="mt-0.5 truncate font-mono text-[11px] text-slate-500">
              {{ c.externalUserId || c.id }}
            </p>
          </div>
          <div class="flex shrink-0 items-center gap-2">
            <AppBadge tone="warning">{{ c.activeEntitlements }} Ent</AppBadge>
            <AppBadge tone="neutral">{{ c.licensesCount }} Key</AppBadge>
          </div>
        </button>
      </div>

      <CustomerDetailPanel
        :detail="detail"
        :loading="loadingDetail"
        :entitlements="entitlements"
        v-model:grantEntitlementId="grantEntitlementId"
        :granting="granting"
        @grant="grantEntitlement"
        @revoke="revokeEntitlement"
      />
    </div>
  </div>
</template>
