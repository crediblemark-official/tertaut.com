<script setup lang="ts">
import type { PlanCheckoutModalState } from "../../composables/usePlanCheckout";
import { useI18n } from "../../composables/useI18n";
import { formatCurrency } from "../../lib/api";
import BrandLogo from "../BrandLogo.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import BottomSheet from "../common/BottomSheet.vue";
import CheckoutChannelPanel from "./orders/CheckoutChannelPanel.vue";

defineProps<{
  modal: PlanCheckoutModalState | null;
  busy: boolean;
  ewalletPhone: string;
}>();

const { t } = useI18n();
const emit = defineEmits<{
  close: [];
  back: [];
  selectMethod: [planTier: string, method: PlanCheckoutModalState["method"], subCode?: string];
  simulate: [];
  "update:ewalletPhone": [val: string];
}>();

const LOCAL_METHODS: Array<{ id: PlanCheckoutModalState["method"]; label: string; sub: string }> = [
  { id: "qris", label: "QRIS", sub: "Scan Instan" },
  { id: "va", label: "Virtual Account", sub: "BNI, BRI, Mandiri, Permata, BSI, CIMB, BSS" },
  { id: "ewallet", label: "E-Wallet", sub: "OVO, ShopeePay, AstraPay" },
  { id: "otc", label: "Gerai Retail", sub: "Alfamart, Indomaret" },
  { id: "card", label: "Kartu", sub: "Visa, Mastercard, JCB" },
  { id: "paylater", label: "Akulaku", sub: "Cicilan PayLater" },
];
</script>

<template>
  <BottomSheet
    :open="Boolean(modal?.open)"
    :maxWidth="modal?.step === 'local' ? '3xl' : 'lg'"
    @close="emit('close')"
  >
    <template #header>
      <div class="flex items-center gap-2.5">
        <BrandLogo :size="22" />
        <AppBadge v-if="modal?.sandboxMode" tone="warning">SANDBOX</AppBadge>
      </div>
    </template>

    <div v-if="modal" class="p-5 text-xs max-sm:p-4">
      <div
        v-if="modal.paid"
        class="my-4 rounded-none border-2 border-slate-950 bg-emerald-100 p-6 text-center wa-cta-offset"
      >
        <p class="text-base font-extrabold text-slate-950">{{ t("planModal.paidTitle") }}</p>
        <p class="mt-1 text-xs text-slate-800">
          {{ t("planModal.paidDesc", { label: modal.label }) }}
        </p>
        <AppButton class="mt-4" @click="emit('close')">{{ t("planModal.done") }}</AppButton>
      </div>

      <!-- Screen 1: Pilih Wilayah / Metode Utama -->
      <div v-else-if="modal.step === 'region'" class="space-y-4">
        <div class="border-b border-slate-200 pb-3">
          <p class="font-mono text-[10px] font-bold uppercase tracking-wider text-amber-700">
            {{ t("planModal.upgradeTitle") }}
          </p>
          <h3 class="mt-0.5 text-base font-extrabold text-slate-950">{{ modal.label }}</h3>
        </div>

        <p class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          {{ t("planModal.chooseMethod") }}
        </p>

        <div class="space-y-3">
          <button
            type="button"
            :disabled="busy"
            @click="emit('selectMethod', modal.planTier, 'qris')"
            class="flex w-full items-center justify-between gap-4 border-2 border-slate-950 bg-surface p-4 text-left transition hover:bg-amber-50 disabled:cursor-not-allowed disabled:opacity-60 wa-btn-neo"
          >
            <div class="min-w-0">
              <div class="flex items-center gap-2">
                <span
                  class="border border-slate-950 bg-amber-300 px-1.5 py-0.5 font-mono text-[10px] font-extrabold text-slate-950"
                >
                  ID
                </span>
                <span class="text-sm font-extrabold text-slate-950">{{
                  t("planModal.localTitle")
                }}</span>
              </div>
              <p class="mt-1 text-xs text-slate-600">
                {{ t("planModal.localSub") }}
              </p>
            </div>
            <div class="shrink-0 text-right">
              <span class="block font-mono text-sm font-extrabold text-slate-950">
                {{ formatCurrency(modal.amountIdr, "IDR") }}
              </span>
              <span class="font-mono text-[11px] font-bold text-amber-700">&rarr;</span>
            </div>
          </button>

          <button
            type="button"
            :disabled="busy"
            @click="emit('selectMethod', modal.planTier, 'polar')"
            class="flex w-full items-center justify-between gap-4 border-2 border-slate-950 bg-surface p-4 text-left transition hover:bg-amber-50 disabled:cursor-not-allowed disabled:opacity-60 wa-btn-neo"
          >
            <div class="min-w-0">
              <div class="flex items-center gap-2">
                <span
                  class="border border-slate-950 bg-slate-950 px-1.5 py-0.5 font-mono text-[10px] font-extrabold text-white"
                >
                  GL
                </span>
                <span class="text-sm font-extrabold text-slate-950">{{
                  t("planModal.globalTitle")
                }}</span>
              </div>
              <p class="mt-1 text-xs text-slate-600">
                {{ busy ? t("planModal.openingEmbed") : t("planModal.globalSub") }}
              </p>
            </div>
            <div class="shrink-0 text-right">
              <span
                v-if="modal.amountUsdCents"
                class="block font-mono text-sm font-extrabold text-slate-950"
              >
                {{ formatCurrency(modal.amountUsdCents, "USD") }}
              </span>
              <span class="font-mono text-[11px] font-bold text-amber-700">&rarr;</span>
            </div>
          </button>
        </div>
      </div>

      <!-- Screen 2: Lokal atau Global Fallback -->
      <div v-else class="space-y-4">
        <div
          class="flex flex-wrap items-center justify-between gap-3 border-2 border-slate-950 bg-slate-50 px-3.5 py-2.5"
        >
          <button
            type="button"
            :disabled="busy"
            @click="emit('back')"
            class="inline-flex items-center gap-1.5 font-mono text-[11px] font-bold text-slate-800 hover:text-amber-700 disabled:opacity-50"
          >
            {{ t("planModal.backToRegion") }}
          </button>
          <div class="flex items-baseline gap-2.5">
            <span class="text-xs font-extrabold text-slate-950">{{ modal.label }}</span>
            <span class="font-mono text-xs font-extrabold text-slate-950">
              {{
                modal.step === "global" && modal.amountUsdCents
                  ? formatCurrency(modal.amountUsdCents, "USD")
                  : formatCurrency(modal.amountIdr, "IDR")
              }}
            </span>
          </div>
        </div>

        <CheckoutChannelPanel
          v-if="modal.step === 'global'"
          :modal="modal"
          :busy="busy"
          :ewalletPhone="ewalletPhone"
          @selectMethod="(t, m, s) => emit('selectMethod', t, m, s)"
          @simulate="emit('simulate')"
          @update:ewalletPhone="(v) => emit('update:ewalletPhone', v)"
        />

        <div v-else class="grid grid-cols-1 gap-4 md:grid-cols-12 md:items-stretch">
          <div class="grid grid-cols-2 gap-2 md:col-span-5 md:grid-cols-1 md:content-start">
            <button
              v-for="m in LOCAL_METHODS"
              :key="m.id"
              type="button"
              :disabled="busy || (m.id === 'otc' && modal.amountIdr > 5_000_000)"
              @click="emit('selectMethod', modal.planTier, m.id)"
              class="flex min-h-[44px] min-w-0 flex-col justify-center rounded-none border-2 border-slate-950 px-3 py-2 text-left transition disabled:cursor-not-allowed disabled:opacity-50"
              :class="
                modal.method === m.id
                  ? 'bg-slate-950 text-white wa-btn-neo'
                  : 'bg-surface text-slate-900 hover:bg-amber-50'
              "
            >
              <span class="text-xs font-bold leading-tight">{{ m.label }}</span>
              <span
                class="mt-0.5 truncate font-mono text-[10px]"
                :class="modal.method === m.id ? 'text-slate-300' : 'text-slate-600'"
              >
                {{ m.id === "otc" && modal.amountIdr > 5_000_000 ? t("planModal.maxOtc") : m.sub }}
              </span>
            </button>
          </div>

          <CheckoutChannelPanel
            :modal="modal"
            :busy="busy"
            :ewalletPhone="ewalletPhone"
            @selectMethod="(t, m, s) => emit('selectMethod', t, m, s)"
            @simulate="emit('simulate')"
            @update:ewalletPhone="(v) => emit('update:ewalletPhone', v)"
          />
        </div>
      </div>
    </div>
  </BottomSheet>
</template>
