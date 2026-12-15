<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useI18n } from "../../composables/useI18n";
import { apiJson, extractApiError } from "../../lib/api";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";
import OfferingMappingPanel from "./entitlements/OfferingMappingPanel.vue";

const props = defineProps<{
  appId: string;
}>();

const { t } = useI18n();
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
    emit("toast", extractApiError(err, t("entitlements.loadFail")), "error");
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
    emit("toast", extractApiError(err, t("entitlements.mapLoadFail")), "error");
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
    emit("toast", t("entitlements.created"), "success");
    await loadData();
  } catch (err) {
    emit("toast", extractApiError(err, t("entitlements.createFail")), "error");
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
    emit("toast", t("entitlements.deleted"), "success");
    await loadData();
  } catch (err) {
    emit("toast", extractApiError(err, t("entitlements.deleteFail")), "error");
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
    emit("toast", t("entitlements.mapSaved"), "success");
    await loadMappings();
  } catch (err) {
    emit("toast", extractApiError(err, t("entitlements.mapSaveFail")), "error");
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
    emit("toast", t("entitlements.mapDeleted"), "success");
    await loadMappings();
  } catch (err) {
    emit("toast", extractApiError(err, t("entitlements.mapDeleteFail")), "error");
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
      <h2 class="text-sm font-bold text-slate-950">{{ t("entitlements.title") }}</h2>
      <p class="mt-0.5 text-xs text-slate-500">
        {{ t("entitlements.subtitle") }}
      </p>
    </div>

    <div class="grid grid-cols-1 gap-6 p-4 lg:grid-cols-12 lg:p-6">
      <div class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-6">
        <h3 class="text-xs font-bold uppercase tracking-wider text-slate-700">
          {{ t("entitlements.step1") }}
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
            :label="t('entitlements.nameLabel')"
            placeholder="Pro Features"
            required
          />
          <AppInput
            id="ent-desc"
            v-model="newDesc"
            :label="t('entitlements.descLabel')"
            :placeholder="t('entitlements.descPlaceholder')"
            class="sm:col-span-2"
          />
          <div class="sm:col-span-2">
            <AppButton type="submit" variant="accent" size="sm" :loading="creating">
              {{ t("entitlements.createBtn") }}
            </AppButton>
          </div>
        </form>

        <div class="divide-y divide-slate-200 border-2 border-slate-950">
          <div v-if="entitlements.length === 0" class="p-4 text-xs text-slate-500">
            {{ t("entitlements.empty") }}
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
              {{ t("entitlements.deleteBtn") }}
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
