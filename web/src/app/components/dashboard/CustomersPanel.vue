<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";
import BottomSheet from "../common/BottomSheet.vue";
import CustomerDetailPanel from "./customers/CustomerDetailPanel.vue";

const props = defineProps<{
  appId: string;
  openCreateModal?: boolean;
}>();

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
        <span class="font-mono text-xs font-extrabold text-slate-950"
          >{{ customers.length }} PELANGGAN</span
        >
        <span v-if="loading" class="font-mono text-[11px] text-slate-500">Memuat...</span>
      </div>
      <form
        @submit.prevent="loadCustomers"
        class="flex items-center gap-2 border-t-2 border-slate-950 px-4 lg:w-72 lg:border-l-2 lg:border-t-0 lg:px-5"
      >
        <AppIcon name="search" :size="14" class="shrink-0 text-slate-500" />
        <input
          v-model="searchQuery"
          type="text"
          aria-label="Filter pelanggan"
          placeholder="Cari email atau app_user_id..."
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
                <th class="px-4 lg:px-5">Pelanggan</th>
                <th class="px-4 lg:px-5">App User ID</th>
                <th class="px-4 lg:px-5">Hak Akses</th>
                <th class="px-4 text-right lg:px-5">Lisensi</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-200 text-xs">
              <tr v-if="customers.length === 0">
                <td colspan="4" class="py-10 text-center text-slate-600">
                  Belum ada customer. Tambahkan manual atau hubungkan checkout/webhook.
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

    <BottomSheet
      :open="Boolean(openCreateModal)"
      title="Tambah Pelanggan"
      maxWidth="lg"
      @close="emit('closeCreateModal')"
    >
      <form
        @submit.prevent="createCustomer().then(() => emit('closeCreateModal'))"
        class="space-y-4 p-5 text-sm"
      >
        <AppInput
          id="cus-email"
          v-model="newEmail"
          type="email"
          label="Email Pelanggan (Utama)"
          placeholder="budi@acme.id"
          required
        />
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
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
        </div>
        <div class="flex justify-end gap-2 pt-2">
          <AppButton variant="secondary" @click="emit('closeCreateModal')">Batal</AppButton>
          <AppButton type="submit" variant="accent" :loading="creating">Tambah</AppButton>
        </div>
      </form>
    </BottomSheet>
  </div>
</template>
