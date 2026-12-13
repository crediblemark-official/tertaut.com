<script setup lang="ts">
import { ref, watch } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import { useI18n } from "../../../composables/useI18n";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

const props = defineProps<{
  open: boolean;
  viewMode: "live" | "test";
}>();

const emit = defineEmits<{
  close: [];
  created: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const { t } = useI18n();
const creating = ref(false);
const formOrderId = ref("");
const formAmount = ref(50000);
const formCurrency = ref("IDR");
const formDescription = ref("");
const formExpiresHours = ref(24);
const formSuccessUrl = ref("");
const createdPayment = ref<any | null>(null);

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) createdPayment.value = null;
  }
);

async function copyLink(url: string) {
  await copyText(url);
  emit("toast", t("managedPayment.copied", { label: "Payment Link" }), "success");
}

async function createPaymentLink() {
  creating.value = true;
  try {
    const res = await apiJson<any>("/v1/payments", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        orderId: formOrderId.value.trim() || undefined,
        amount: Number(formAmount.value) || 0,
        currency: formCurrency.value,
        description: formDescription.value.trim() || undefined,
        expiresInHours: Number(formExpiresHours.value) || 24,
        successReturnUrl: formSuccessUrl.value.trim() || undefined,
        testMode: props.viewMode === "test",
      }),
    });
    createdPayment.value = res;
    emit("toast", t("managedPayment.createSuccess"), "success");
    emit("created");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("managedPayment.createError")), "error");
  } finally {
    creating.value = false;
  }
}
</script>

<template>
  <BottomSheet
    :open="open"
    :title="t('managedPayment.createLink')"
    maxWidth="lg"
    @close="emit('close')"
  >
    <div class="space-y-4 p-5 text-sm">
      <div
        v-if="createdPayment"
        class="space-y-3 border-2 border-slate-950 bg-emerald-50 p-4 text-xs"
      >
        <div class="font-bold text-emerald-900">{{ t("managedPayment.linkReady") }}</div>
        <div class="break-all font-mono text-slate-900">{{ createdPayment.payment_link_url }}</div>
        <div class="flex flex-wrap gap-2">
          <AppButton size="sm" variant="accent" @click="copyLink(createdPayment.payment_link_url)">
            {{ t("managedPayment.copyUrl") }}
          </AppButton>
          <a :href="createdPayment.payment_link_url" target="_blank" rel="noopener noreferrer">
            <AppButton size="sm" variant="secondary">{{
              t("managedPayment.openPayPage")
            }}</AppButton>
          </a>
        </div>
      </div>

      <form @submit.prevent="createPaymentLink" class="space-y-3">
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <AppInput
            id="cp-order"
            v-model="formOrderId"
            :label="t('managedPayment.orderIdLabel')"
            placeholder="ORD-2026-001"
            mono
          />
          <AppInput
            id="cp-amount"
            v-model="formAmount"
            type="number"
            :label="t('managedPayment.amountLabel')"
            required
            mono
          />
        </div>
        <div class="grid grid-cols-2 gap-3">
          <div class="space-y-1.5">
            <label
              for="cp-cur"
              class="block font-mono text-[11px] font-bold uppercase tracking-wider"
            >
              {{ t("managedPayment.currencyLabel") }}
            </label>
            <select
              id="cp-cur"
              v-model="formCurrency"
              class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium"
            >
              <option value="IDR">IDR</option>
              <option value="USD">USD</option>
            </select>
          </div>
          <AppInput
            id="cp-exp"
            v-model="formExpiresHours"
            type="number"
            :label="t('managedPayment.expiresLabel')"
            mono
          />
        </div>
        <AppInput
          id="cp-desc"
          v-model="formDescription"
          :label="t('managedPayment.descLabel')"
          :placeholder="t('managedPayment.descPlaceholder')"
        />
        <AppInput
          id="cp-ret"
          v-model="formSuccessUrl"
          :label="t('managedPayment.successUrlLabel')"
          placeholder="https://app.kamu.com/success"
          mono
        />
        <div class="flex justify-end gap-2 pt-2">
          <AppButton variant="secondary" @click="emit('close')">{{
            t("managedPayment.close")
          }}</AppButton>
          <AppButton type="submit" variant="accent" :loading="creating">{{
            t("managedPayment.createLink")
          }}</AppButton>
        </div>
      </form>
    </div>
  </BottomSheet>
</template>
