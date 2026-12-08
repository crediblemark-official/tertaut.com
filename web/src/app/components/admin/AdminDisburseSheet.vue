<script setup lang="ts">
import { ref, watch } from "vue";
import { useI18n } from "../../composables/useI18n";
import { formatCurrency } from "../../lib/api";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";
import BottomSheet from "../common/BottomSheet.vue";

const { t } = useI18n();

const props = defineProps<{
  payout: any | null;
  sandboxMode: boolean;
  busy: boolean;
}>();

const emit = defineEmits<{
  close: [];
  submit: [
    payload: {
      payoutId: string;
      bankCode: string;
      accountHolderName: string;
      accountNumber: string;
      description: string;
    },
  ];
}>();

const bankCode = ref("");
const accountHolderName = ref("");
const accountNumber = ref("");
const description = ref("Tertaut MoR Payout");

watch(
  () => props.payout,
  (next) => {
    if (!next) return;
    const parts = String(next.destinationLabel || "")
      .split("·")
      .map((s: string) => s.trim())
      .filter(Boolean);
    bankCode.value = parts.length >= 3 ? parts[0].toUpperCase() : "";
    accountNumber.value = parts.length >= 3 ? parts[1] : "";
    accountHolderName.value = parts.length >= 3 ? parts[2] : next.builderName || "";
    description.value = `Tertaut MoR Payout (${next.destinationLabel || next.id})`;
  },
  { immediate: true }
);

function onSubmit() {
  if (!props.payout) return;
  emit("submit", {
    payoutId: props.payout.id,
    bankCode: bankCode.value.trim().toUpperCase(),
    accountHolderName: accountHolderName.value.trim(),
    accountNumber: accountNumber.value.trim(),
    description: description.value.trim(),
  });
}
</script>

<template>
  <BottomSheet
    :open="Boolean(payout)"
    :title="t('admin.disburseTitle')"
    maxWidth="lg"
    @close="emit('close')"
  >
    <form v-if="payout" @submit.prevent="onSubmit" class="space-y-4 p-5 text-sm">
      <div
        class="flex flex-wrap items-center justify-between gap-2 border-2 border-slate-950 bg-slate-50 px-3 py-2.5 text-xs"
      >
        <div>
          <span class="font-mono font-bold text-slate-950">{{
            payout.builderEmail || payout.userId
          }}</span>
          <p class="mt-0.5 text-slate-600">
            {{ payout.destinationLabel }} ({{ payout.destinationType }})
          </p>
        </div>
        <span class="font-mono text-sm font-extrabold text-slate-950">
          {{ formatCurrency(payout.amountCents, payout.currency) }}
        </span>
      </div>

      <p
        v-if="sandboxMode"
        class="border-2 border-slate-950 bg-amber-100 px-3 py-2 font-mono text-[11px] font-bold text-slate-950"
      >
        {{ t("admin.disburseSandboxHint") }}
      </p>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppInput
          id="ad-bank"
          v-model="bankCode"
          :label="t('admin.bankCodeLabel')"
          placeholder="BCA / MANDIRI / BRI / BNI"
          :required="!sandboxMode"
          mono
        />
        <AppInput
          id="ad-acct"
          v-model="accountNumber"
          :label="t('admin.accountNumberLabel')"
          placeholder="1234567890"
          :required="!sandboxMode"
          mono
        />
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <AppInput
          id="ad-holder"
          v-model="accountHolderName"
          :label="t('admin.accountHolderLabel')"
          placeholder="Nama Pemilik Rekening"
          :required="!sandboxMode"
        />
        <AppInput
          id="ad-desc"
          v-model="description"
          :label="t('payout.notes')"
          placeholder="Tertaut MoR Payout"
        />
      </div>

      <div class="flex justify-end gap-2 pt-2">
        <AppButton variant="secondary" @click="emit('close')">{{ t("common.cancel") }}</AppButton>
        <AppButton type="submit" :loading="busy">{{ t("admin.payoutApprove") }}</AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
