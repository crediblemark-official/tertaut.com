<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import AppSelect from "../../common/AppSelect.vue";
import BottomSheet from "../../common/BottomSheet.vue";

const { t } = useI18n();

defineProps<{
  open: boolean;
  creating: boolean;
}>();

const emit = defineEmits<{
  close: [];
  submit: [
    payload: {
      name: string;
      slug: string;
      appType: string;
      productMode: string;
      priceCents: number;
      currency: string;
      planName: string;
      pricingModel: string;
      billingInterval?: string;
      maxSeats: number;
      licenseType: string;
    },
  ];
}>();

const name = ref("");
const slug = ref("");
const priceCents = ref(299000);
const currency = ref("IDR");
const planName = ref("Paket Utama");
const priceSchedule = ref<"one_time" | "sub_month" | "sub_year">("one_time");

function onSubmit() {
  const isSub = priceSchedule.value !== "one_time";
  emit("submit", {
    name: name.value,
    slug: slug.value,
    appType: "desktop_onprem",
    productMode: "hybrid",
    priceCents: Number(priceCents.value) || 0,
    currency: currency.value,
    planName: planName.value.trim() || "Paket Utama",
    pricingModel: isSub ? "subscription" : "one_time",
    billingInterval:
      priceSchedule.value === "sub_year"
        ? "year"
        : priceSchedule.value === "sub_month"
          ? "month"
          : undefined,
    maxSeats: 3,
    licenseType: "node_locked",
  });
  name.value = "";
  slug.value = "";
}
</script>

<template>
  <BottomSheet :open="open" :title="t('products.modalTitle')" maxWidth="lg" @close="emit('close')">
    <form @submit.prevent="onSubmit" class="space-y-3.5 p-5 text-sm">
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppInput
          id="np-name"
          v-model="name"
          :label="t('products.nameLabel')"
          :placeholder="t('products.namePlaceholder')"
          required
        />
        <AppInput
          id="np-slug"
          v-model="slug"
          :label="t('products.slugLabel')"
          placeholder="studio-audio-pro"
          mono
        />
      </div>

      <div class="space-y-3 border-2 border-slate-950 bg-slate-50 p-3">
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <AppInput
            id="np-plan"
            v-model="planName"
            :label="t('products.planNameLabel')"
            placeholder="Paket Utama"
          />
          <AppSelect id="np-sched" v-model="priceSchedule" :label="t('products.priceModelLabel')">
            <option value="one_time">{{ t("products.oneTimeOpt") }}</option>
            <option value="sub_month">{{ t("products.monthlyOpt") }}</option>
            <option value="sub_year">{{ t("products.yearlyOpt") }}</option>
          </AppSelect>
        </div>
        <div class="grid grid-cols-2 gap-3">
          <AppInput
            id="np-price"
            v-model="priceCents"
            type="number"
            :label="t('products.priceLabel')"
            mono
          />
          <AppSelect id="np-cur" v-model="currency" :label="t('products.currencyLabel')">
            <option value="IDR">IDR</option>
            <option value="USD">USD</option>
          </AppSelect>
        </div>
      </div>
      <div class="flex justify-end gap-2 pt-1">
        <AppButton variant="secondary" @click="emit('close')">{{ t("common.cancel") }}</AppButton>
        <AppButton type="submit" :loading="creating">{{ t("products.createSubmit") }}</AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
