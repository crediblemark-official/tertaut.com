<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import { apiJson, extractApiError } from "../../../lib/api";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import AppSelect from "../../common/AppSelect.vue";
import BottomSheet from "../../common/BottomSheet.vue";

const { t } = useI18n();
const props = defineProps<{
  open: boolean;
  appId: string;
}>();

const emit = defineEmits<{
  close: [];
  created: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const name = ref("");
const pricingModel = ref<
  "one_time" | "subscription" | "perpetual_maintenance" | "credit_pack" | "pwyw"
>("one_time");
const billingInterval = ref<"month" | "year">("month");
const amountIdr = ref(299000);
const amountUsdCents = ref(1900);
const minAmountIdr = ref(50000);
const licenseType = ref("node_locked");
const maxSeats = ref(3);
const maintenanceDays = ref(365);
const creditsGrant = ref(1000);
const externalPriceId = ref("");
const savingPlan = ref(false);

async function createPlan() {
  if (!name.value.trim()) return;
  savingPlan.value = true;
  try {
    await apiJson(`/v1/products/${encodeURIComponent(props.appId)}/prices`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: name.value.trim(),
        pricingModel: pricingModel.value,
        billingInterval: pricingModel.value === "subscription" ? billingInterval.value : undefined,
        amountIdr: amountIdr.value,
        amountUsdCents: amountUsdCents.value,
        minAmountIdr: pricingModel.value === "pwyw" ? minAmountIdr.value : undefined,
        licenseType:
          pricingModel.value === "perpetual_maintenance" ? "perpetual_fallback" : licenseType.value,
        maxSeats: maxSeats.value,
        maintenanceDays:
          pricingModel.value === "perpetual_maintenance" ? maintenanceDays.value : undefined,
        creditsGrant: pricingModel.value === "credit_pack" ? creditsGrant.value : undefined,
        externalPriceId: externalPriceId.value.trim() || undefined,
      }),
    });
    name.value = "";
    externalPriceId.value = "";
    emit("toast", t("planCatalog.added"));
    emit("created");
    emit("close");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("planCatalog.addFail")), "error");
  } finally {
    savingPlan.value = false;
  }
}
</script>

<template>
  <BottomSheet
    :open="open"
    :title="t('planCatalog.modalTitle')"
    maxWidth="lg"
    @close="emit('close')"
  >
    <form @submit.prevent="createPlan" class="space-y-4 p-5 text-sm">
      <AppInput
        id="prc-name"
        v-model="name"
        :label="t('planCatalog.nameLabel')"
        placeholder="Solo Lifetime / Studio Floating"
        required
      />
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppSelect id="prc-model" v-model="pricingModel" :label="t('planCatalog.modelLabel')">
          <option value="one_time">One-Time</option>
          <option value="subscription">Subscription</option>
          <option value="perpetual_maintenance">Perpetual + Maint</option>
          <option value="credit_pack">Credit Pack</option>
          <option value="pwyw">Pay-What-You-Want</option>
        </AppSelect>
        <AppSelect
          v-if="pricingModel === 'subscription'"
          id="prc-interval"
          v-model="billingInterval"
          :label="t('planCatalog.intervalLabel')"
        >
          <option value="month">{{ t("planCatalog.monthly") }}</option>
          <option value="year">{{ t("planCatalog.yearly") }}</option>
        </AppSelect>
        <AppInput
          v-else
          id="prc-seats"
          v-model="maxSeats"
          type="number"
          :label="t('planCatalog.maxSeats')"
          mono
        />
      </div>
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppInput
          id="prc-idr"
          v-model="amountIdr"
          type="number"
          :label="t('planCatalog.priceIdr')"
          mono
        />
        <AppInput
          id="prc-usd"
          v-model="amountUsdCents"
          type="number"
          :label="t('planCatalog.priceUsd')"
          mono
        />
      </div>
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppSelect id="prc-lic" v-model="licenseType" :label="t('planCatalog.licType')" mono>
          <option value="node_locked">node_locked</option>
          <option value="floating">floating</option>
          <option value="perpetual_fallback">perpetual_fallback</option>
          <option value="domain_bound">domain_bound</option>
          <option value="server_bound">server_bound</option>
          <option value="hardware_feature">hardware_feature</option>
        </AppSelect>
        <AppInput
          v-if="pricingModel === 'perpetual_maintenance'"
          id="prc-maint"
          v-model="maintenanceDays"
          type="number"
          :label="t('planCatalog.maintDays')"
          mono
        />
        <AppInput
          v-else-if="pricingModel === 'credit_pack'"
          id="prc-cred"
          v-model="creditsGrant"
          type="number"
          :label="t('planCatalog.bonusCredits')"
          mono
        />
        <AppInput
          v-else-if="pricingModel === 'pwyw'"
          id="prc-min"
          v-model="minAmountIdr"
          type="number"
          :label="t('planCatalog.minIdr')"
          mono
        />
      </div>
      <AppInput
        id="prc-ext-id"
        v-model="externalPriceId"
        :label="t('planCatalog.extIdLabel')"
        :placeholder="t('planCatalog.extIdPlaceholder')"
        mono
      />
      <div class="flex justify-end gap-2 pt-2">
        <AppButton variant="secondary" @click="emit('close')">{{
          t("planCatalog.cancel")
        }}</AppButton>
        <AppButton type="submit" :loading="savingPlan">{{ t("planCatalog.save") }}</AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
