<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import { apiJson, extractApiError } from "../../../lib/api";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

const props = defineProps<{
  open: boolean;
  availableCents: number;
}>();

const emit = defineEmits<{
  close: [];
  submitted: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const { t } = useI18n();
const payoutDestType = ref("bank_local");
const bankCode = ref("BCA");
const accountNumber = ref("");
const accountHolder = ref("");
const payoutDestLabel = ref("");
const payoutAmount = ref(100000);
const requestingPayout = ref(false);

async function submitPayout() {
  const label =
    payoutDestType.value === "bank_local"
      ? `${bankCode.value.trim().toUpperCase()} · ${accountNumber.value.trim()} · ${accountHolder.value.trim()}`
      : payoutDestLabel.value.trim();
  const validBank =
    payoutDestType.value !== "bank_local" ||
    (bankCode.value.trim() && accountNumber.value.trim() && accountHolder.value.trim());
  if (!validBank || !label || payoutAmount.value <= 0) {
    emit("toast", t("payout.invalidForm"), "error");
    return;
  }
  if (payoutAmount.value > props.availableCents) {
    emit("toast", t("payout.exceedsBalance"), "error");
    return;
  }
  requestingPayout.value = true;
  try {
    await apiJson("/v1/account/payouts", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        destinationType: payoutDestType.value,
        destinationLabel: label,
        amountCents: payoutAmount.value,
      }),
    });
    accountNumber.value = "";
    accountHolder.value = "";
    payoutDestLabel.value = "";
    emit("close");
    emit("toast", t("payout.submittedToast"));
    emit("submitted");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("common.errorGeneric")), "error");
  } finally {
    requestingPayout.value = false;
  }
}
</script>

<template>
  <BottomSheet :open="open" :title="t('payout.requestBtn')" maxWidth="lg" @close="emit('close')">
    <form @submit.prevent="submitPayout" class="space-y-4 p-5 text-sm">
      <p class="text-xs text-slate-600">{{ t("payout.formDesc") }}</p>
      <div class="space-y-1.5">
        <label
          for="payout-type"
          class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
          >{{ t("payout.channelLabel") }}</label
        >
        <select
          id="payout-type"
          v-model="payoutDestType"
          class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950"
        >
          <option value="bank_local">{{ t("payout.bankLocalOpt") }}</option>
          <option value="usdc" disabled>{{ t("payout.usdcOpt") }}</option>
        </select>
      </div>
      <template v-if="payoutDestType === 'bank_local'">
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <AppInput
            id="payout-bank"
            v-model="bankCode"
            :label="t('admin.bankCodeLabel')"
            placeholder="BCA / MANDIRI / BRI"
            required
            mono
          />
          <AppInput
            id="payout-acct"
            v-model="accountNumber"
            :label="t('admin.accountNumberLabel')"
            placeholder="1234567890"
            required
            mono
          />
        </div>
        <AppInput
          id="payout-holder"
          v-model="accountHolder"
          :label="t('admin.accountHolderLabel')"
          placeholder="Nama Pemilik Rekening"
          required
        />
      </template>
      <AppInput
        v-else
        id="payout-dest"
        v-model="payoutDestLabel"
        :label="t('payout.walletLabel')"
        placeholder="0x..."
        required
        mono
      />
      <AppInput
        id="payout-amount"
        v-model="payoutAmount"
        type="number"
        :label="`${t('payout.amount')} (${payoutDestType === 'usdc' ? 'USDC cents' : 'IDR'})`"
        mono
      />
      <div class="flex justify-end gap-2 pt-2">
        <AppButton variant="secondary" @click="emit('close')">{{ t("common.cancel") }}</AppButton>
        <AppButton type="submit" variant="accent" :loading="requestingPayout">{{
          t("payout.requestBtn")
        }}</AppButton>
      </div>
    </form>
  </BottomSheet>
</template>
