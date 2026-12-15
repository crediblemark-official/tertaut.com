<script setup lang="ts">
import type { PlanCheckoutModalState } from "../../../composables/usePlanCheckout";
import { useI18n } from "../../../composables/useI18n";
import { usePolarEmbed } from "../../../lib/polarEmbed";
import { EWALLETS, OTCS, VA_BANKS } from "../../../lib/planCheckoutTypes";
import { copyText } from "../../../lib/api";
import AppButton from "../../common/AppButton.vue";
import AppSelect from "../../common/AppSelect.vue";

defineProps<{
  modal: PlanCheckoutModalState;
  busy: boolean;
  ewalletPhone: string;
}>();

const { t } = useI18n();
const { embedBusy, openPolarEmbed } = usePolarEmbed();

const emit = defineEmits<{
  selectMethod: [planTier: string, method: PlanCheckoutModalState["method"], subCode?: string];
  simulate: [];
  "update:ewalletPhone": [val: string];
}>();
</script>

<template>
  <div
    class="flex h-full flex-col justify-between rounded-none border-2 border-slate-950 bg-slate-50 p-4 md:col-span-7"
  >
    <div>
      <div
        v-if="modal.errorMsg"
        class="mb-3 rounded-none border-2 border-slate-950 bg-rose-50 p-3 text-xs font-semibold text-rose-800"
      >
        {{ modal.errorMsg }}
      </div>

      <div v-if="modal.method === 'qris'" class="flex flex-col items-center py-2 text-center">
        <img
          v-if="modal.qrDataUrl"
          :src="modal.qrDataUrl"
          alt="QRIS Tertaut"
          class="h-56 w-56 sm:h-60 sm:w-60"
        />
      </div>

      <div v-else-if="modal.method === 'va'" class="space-y-3">
        <AppSelect
          id="checkout-va-bank"
          :label="t('planModal.selectVaBank')"
          mono
          :disabled="busy"
          :modelValue="modal.bankCode"
          @update:modelValue="(code) => emit('selectMethod', modal.planTier, 'va', code)"
        >
          <option v-for="b in VA_BANKS" :key="b.code" :value="b.code">
            {{ b.code }} · {{ b.name }}
          </option>
        </AppSelect>

        <div
          class="flex items-center justify-between rounded-none border-2 border-slate-950 bg-surface p-4"
        >
          <div>
            <p class="font-mono text-[10px] font-bold uppercase text-slate-600">
              {{ t("planModal.vaLabel", { bank: modal.bankCode }) }}
            </p>
            <p class="mt-1 font-mono text-lg font-extrabold text-slate-950">
              {{
                busy
                  ? t("planModal.creatingNumber")
                  : modal.accountNumber || t("planModal.notAvailable")
              }}
            </p>
          </div>
          <AppButton
            v-if="modal.accountNumber && !busy"
            variant="secondary"
            size="sm"
            @click="copyText(modal.accountNumber)"
          >
            {{ t("planModal.copy") }}
          </AppButton>
        </div>
      </div>

      <div v-else-if="modal.method === 'ewallet'" class="space-y-3">
        <AppSelect
          id="checkout-ewallet"
          :label="t('planModal.selectEwallet')"
          mono
          :disabled="busy"
          :modelValue="modal.channelCode"
          @update:modelValue="(code) => emit('selectMethod', modal.planTier, 'ewallet', code)"
        >
          <option v-for="ew in EWALLETS" :key="ew.code" :value="ew.code">
            {{ ew.code }} · {{ ew.name }}
          </option>
        </AppSelect>

        <div class="space-y-3 rounded-none border-2 border-slate-950 bg-surface p-4">
          <div v-if="modal.channelCode === 'OVO'" class="flex gap-2">
            <input
              :value="ewalletPhone"
              @input="emit('update:ewalletPhone', ($event.target as HTMLInputElement).value)"
              type="tel"
              placeholder="081234567890"
              class="min-h-[44px] min-w-0 flex-1 rounded-none border-2 border-slate-950 bg-surface px-3 font-mono text-xs"
            />
            <AppButton
              variant="secondary"
              size="sm"
              :disabled="busy"
              @click="emit('selectMethod', modal.planTier, 'ewallet', 'OVO')"
            >
              {{ t("planModal.send") }}
            </AppButton>
          </div>
          <a v-if="modal.actionUrl" :href="modal.actionUrl" target="_blank" rel="noopener">
            <AppButton size="sm">{{
              t("planModal.openEwallet", { code: modal.channelCode })
            }}</AppButton>
          </a>
        </div>
      </div>

      <div v-else-if="modal.method === 'otc'" class="space-y-3">
        <AppSelect
          id="checkout-otc"
          :label="t('planModal.selectOtc')"
          mono
          :disabled="busy"
          :modelValue="modal.channelCode"
          @update:modelValue="(code) => emit('selectMethod', modal.planTier, 'otc', code)"
        >
          <option v-for="otc in OTCS" :key="otc.code" :value="otc.code">
            {{ otc.code }} · {{ otc.name }}
          </option>
        </AppSelect>

        <div
          class="flex items-center justify-between rounded-none border-2 border-slate-950 bg-surface p-4"
        >
          <div>
            <p class="font-mono text-[10px] font-bold uppercase text-slate-600">
              {{ t("planModal.otcCode", { code: modal.channelCode }) }}
            </p>
            <p class="mt-1 font-mono text-lg font-extrabold text-slate-950">
              {{
                busy
                  ? t("planModal.creatingCode")
                  : modal.paymentCode || t("planModal.notAvailable")
              }}
            </p>
          </div>
          <AppButton
            v-if="modal.paymentCode && !busy"
            variant="secondary"
            size="sm"
            @click="copyText(modal.paymentCode)"
          >
            {{ t("planModal.copy") }}
          </AppButton>
        </div>
      </div>

      <div
        v-else-if="modal.method === 'polar'"
        class="rounded-none border border-slate-200 bg-surface p-4"
      >
        <p class="font-mono text-[10px] font-bold uppercase tracking-wider text-amber-700">
          {{ t("planModal.globalHeader") }}
        </p>
        <p class="mt-1.5 text-xs leading-relaxed text-slate-700">
          {{ t("planModal.globalDesc") }}
        </p>
        <div class="mt-3 flex flex-wrap items-center gap-3">
          <AppButton
            v-if="modal.checkoutUrl"
            size="sm"
            :loading="embedBusy"
            @click="openPolarEmbed(modal.checkoutUrl)"
          >
            {{ t("planModal.payPolar") }}
          </AppButton>
          <a
            v-if="modal.checkoutUrl"
            :href="modal.checkoutUrl"
            target="_blank"
            rel="noopener"
            class="font-mono text-[11px] font-bold text-amber-700 underline hover:text-slate-950"
          >
            {{ t("planModal.openNewTab") }}
          </a>
        </div>
      </div>

      <div v-else class="rounded-none border border-slate-200 bg-surface p-4">
        <p class="text-xs text-slate-700">
          {{ modal.method === "card" ? t("planModal.cardDesc") : t("planModal.paylaterDesc") }}
        </p>
        <a
          v-if="modal.checkoutUrl"
          :href="modal.checkoutUrl"
          target="_blank"
          rel="noopener"
          class="mt-3 inline-block"
        >
          <AppButton size="sm">{{ t("planModal.continue") }}</AppButton>
        </a>
      </div>
    </div>

    <div
      class="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 pt-3 text-xs text-slate-600"
    >
      <span class="font-mono">{{
        busy ? t("planModal.connecting") : t("planModal.waitingPay")
      }}</span>
      <button
        v-if="modal.sandboxMode && modal.method !== 'polar'"
        type="button"
        :disabled="busy"
        @click="emit('simulate')"
        class="font-semibold text-amber-700 underline"
      >
        {{ t("planModal.simulatePay") }}
      </button>
    </div>
  </div>
</template>
