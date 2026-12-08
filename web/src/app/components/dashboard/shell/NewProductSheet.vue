<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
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
      billingTrack: string;
      startWith: "empty" | "import";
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
const billingTrack = ref("managed_mor");
const startWith = ref<"empty" | "import">("empty");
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
    billingTrack: billingTrack.value,
    startWith: startWith.value,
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
          <div class="space-y-1.5">
            <label
              for="np-sched"
              class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
              >{{ t("products.priceModelLabel") }}</label
            >
            <select
              id="np-sched"
              v-model="priceSchedule"
              class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950"
            >
              <option value="one_time">{{ t("products.oneTimeOpt") }}</option>
              <option value="sub_month">{{ t("products.monthlyOpt") }}</option>
              <option value="sub_year">{{ t("products.yearlyOpt") }}</option>
            </select>
          </div>
        </div>
        <div class="grid grid-cols-2 gap-3">
          <AppInput
            id="np-price"
            v-model="priceCents"
            type="number"
            :label="t('products.priceLabel')"
            mono
          />
          <div class="space-y-1.5">
            <label
              for="np-cur"
              class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
              >{{ t("products.currencyLabel") }}</label
            >
            <select
              id="np-cur"
              v-model="currency"
              class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950"
            >
              <option value="IDR">IDR</option>
              <option value="USD">USD</option>
            </select>
          </div>
        </div>
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div class="space-y-1.5">
          <label
            for="np-track"
            class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
            >{{ t("products.paymentTrackLabel") }}</label
          >
          <select
            id="np-track"
            v-model="billingTrack"
            class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950"
          >
            <option value="managed_mor">Tertaut MoR (/pay & Cairkan)</option>
            <option value="byo_gateway">Kait Web Sendiri (Midtrans/Mayar)</option>
          </select>
        </div>
        <div class="space-y-1.5">
          <span
            class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
            >{{ t("products.startWithLabel") }}</span
          >
          <div class="grid grid-cols-2 gap-2">
            <label
              class="flex h-[44px] cursor-pointer items-center gap-2 border-2 border-slate-950 bg-surface px-2.5 text-xs font-semibold"
            >
              <input v-model="startWith" type="radio" value="empty" />
              <span>{{ t("products.startEmpty") }}</span>
            </label>
            <label
              class="flex h-[44px] cursor-pointer items-center gap-2 border-2 border-slate-950 bg-surface px-2.5 text-xs font-semibold"
            >
              <input v-model="startWith" type="radio" value="import" />
              <span>{{ t("products.startImport") }}</span>
            </label>
          </div>
        </div>
      </div>
      <div class="flex justify-end gap-2 pt-1">
        <AppButton variant="secondary" @click="emit('close')">{{ t("common.cancel") }}</AppButton>
        <AppButton type="submit" :loading="creating">{{ t("products.createSubmit") }}</AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
