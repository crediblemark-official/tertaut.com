<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";
import OfferingMappingPanel from "./entitlements/OfferingMappingPanel.vue";

const props = defineProps<{
  appId: string;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
}>();

const entitlements = ref<any[]>([]);
const prices = ref<any[]>([]);
const selectedPriceId = ref("");
const mappings = ref<any[]>([]);

const newKey = ref("");
const newName = ref("");
const newDesc = ref("");
const creating = ref(false);

const mapEntitlementId = ref("");
const mapQuota = ref("");
const mapAutoLicense = ref(true);
const mappingBusy = ref(false);

async function loadData() {
  try {
    const [entRes, priceRes] = await Promise.all([
      apiJson(`/v1/products/${encodeURIComponent(props.appId)}/entitlements`),
      apiJson(`/v1/products/${encodeURIComponent(props.appId)}/prices`),
    ]);
    entitlements.value = entRes.entitlements || [];
    prices.value = priceRes.prices || [];
    if (!mapEntitlementId.value && entitlements.value.length > 0) {
      mapEntitlementId.value = entitlements.value[0].id;
    }
    if (!selectedPriceId.value && prices.value.length > 0) {
      selectedPriceId.value = prices.value[0].id;
    }
    if (selectedPriceId.value) {
      await loadMappings();
    }
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal memuat entitlements"), "error");
  }
}

async function loadMappings() {
  if (!selectedPriceId.value) {
    mappings.value = [];
    return;
  }
  try {
    const res = await apiJson(
      `/v1/products/${encodeURIComponent(props.appId)}/offerings/${encodeURIComponent(selectedPriceId.value)}/entitlements`
    );
    mappings.value = res.mappings || [];
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal memuat mapping offering"), "error");
  }
}

async function createEntitlement() {
  if (!newKey.value.trim() || !newName.value.trim()) return;
  creating.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.appId)}/entitlements`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        key: newKey.value.trim(),
        name: newName.value.trim(),
        description: newDesc.value.trim(),
      }),
    });
    newKey.value = "";
    newName.value = "";
    newDesc.value = "";
    emit("toast", "Entitlement dibuat", "success");
    await loadData();
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal membuat entitlement"), "error");
  } finally {
    creating.value = false;
  }
}

async function deleteEntitlement(id: string) {
  try {
    await apiJson(
      `/v1/products/${encodeURIComponent(props.appId)}/entitlements/${encodeURIComponent(id)}`,
      { method: "DELETE" }
    );
    emit("toast", "Entitlement dihapus", "success");
    await loadData();
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal menghapus entitlement"), "error");
  }
}

async function attachMapping() {
  if (!selectedPriceId.value || !mapEntitlementId.value) return;
  mappingBusy.value = true;
  try {
    const quota = mapQuota.value.trim() ? Number(mapQuota.value.trim()) : null;
    await apiJson(
      `/v1/products/${encodeURIComponent(props.appId)}/offerings/${encodeURIComponent(selectedPriceId.value)}/entitlements`,
      {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          entitlementId: mapEntitlementId.value,
          quotaAmount: Number.isFinite(quota) ? quota : null,
          autoIssueLicense: mapAutoLicense.value,
        }),
      }
    );
    mapQuota.value = "";
    emit("toast", "Mapping offering disimpan", "success");
    await loadMappings();
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal menyimpan mapping"), "error");
  } finally {
    mappingBusy.value = false;
  }
}

async function removeMapping(entitlementId: string) {
  if (!selectedPriceId.value) return;
  try {
    await apiJson(
      `/v1/products/${encodeURIComponent(props.appId)}/offerings/${encodeURIComponent(selectedPriceId.value)}/entitlements/${encodeURIComponent(entitlementId)}`,
      { method: "DELETE" }
    );
    emit("toast", "Mapping dihapus", "success");
    await loadMappings();
  } catch (err) {
    emit("toast", extractApiError(err, "Gagal menghapus mapping"), "error");
  }
}

watch(
  () => props.appId,
  () => {
    selectedPriceId.value = "";
    void loadData();
  }
);

watch(selectedPriceId, () => {
  void loadMappings();
});

onMounted(() => {
  void loadData();
});
</script>

<template>
  <div class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <div class="px-4 py-5 lg:px-6">
      <h2 class="text-sm font-bold text-slate-950">Entitlements & Offerings Mapping</h2>
      <p class="mt-0.5 text-xs text-slate-500">
        Pisahkan kode aplikasi dari harga. Aplikasi cukup cek
        <code class="font-mono">hasEntitlement("pro_features")</code>.
      </p>
    </div>

    <div class="grid grid-cols-1 gap-6 p-4 lg:grid-cols-12 lg:p-6">
      <div class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-6">
        <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700">
          1. Definisi Entitlement
        </h3>
        <form @submit.prevent="createEntitlement" class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <AppInput
            id="ent-key"
            v-model="newKey"
            label="Key (Identifier)"
            placeholder="pro_features"
            mono
            required
          />
          <AppInput
            id="ent-name"
            v-model="newName"
            label="Nama Tampilan"
            placeholder="Pro Features"
            required
          />
          <AppInput
            id="ent-desc"
            v-model="newDesc"
            label="Deskripsi (Opsional)"
            placeholder="Akses penuh export & AI"
            class="sm:col-span-2"
          />
          <div class="sm:col-span-2">
            <AppButton type="submit" variant="accent" size="sm" :loading="creating"
              >+ Buat Entitlement</AppButton
            >
          </div>
        </form>

        <div class="divide-y divide-slate-200 border-2 border-slate-950">
          <div v-if="entitlements.length === 0" class="p-4 text-xs text-slate-500">
            Belum ada entitlement.
          </div>
          <div
            v-for="e in entitlements"
            :key="e.id"
            class="flex items-center justify-between px-3.5 py-2.5 text-xs"
          >
            <div>
              <span class="font-mono font-bold text-slate-950">{{ e.key }}</span>
              <span class="ml-2 text-slate-600">{{ e.name }}</span>
              <p v-if="e.description" class="text-[11px] text-slate-400">{{ e.description }}</p>
            </div>
            <button
              type="button"
              @click="deleteEntitlement(e.id)"
              class="text-[11px] font-semibold text-rose-600 hover:underline"
            >
              Hapus
            </button>
          </div>
        </div>
      </div>

      <OfferingMappingPanel
        :prices="prices"
        :entitlements="entitlements"
        :mappings="mappings"
        v-model:selectedPriceId="selectedPriceId"
        v-model:mapEntitlementId="mapEntitlementId"
        v-model:mapQuota="mapQuota"
        v-model:mapAutoLicense="mapAutoLicense"
        :mappingBusy="mappingBusy"
        @attach="attachMapping"
        @remove="removeMapping"
      />
    </div>
  </div>
</template>
