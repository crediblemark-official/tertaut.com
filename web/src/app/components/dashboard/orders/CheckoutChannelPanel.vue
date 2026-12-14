<script setup lang="ts">
import type { PlanCheckoutModalState } from "../../../composables/usePlanCheckout";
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
          label="Pilih Bank Virtual Account"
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
              VA {{ modal.bankCode }}
            </p>
            <p class="mt-1 font-mono text-lg font-extrabold text-slate-950">
              {{ busy ? "Membuat nomor..." : modal.accountNumber || "Belum tersedia" }}
            </p>
          </div>
          <AppButton
            v-if="modal.accountNumber && !busy"
            variant="secondary"
            size="sm"
            @click="copyText(modal.accountNumber)"
          >
            Salin
          </AppButton>
        </div>
      </div>

      <div v-else-if="modal.method === 'ewallet'" class="space-y-3">
        <AppSelect
          id="checkout-ewallet"
          label="Pilih E-Wallet"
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
              Kirim
            </AppButton>
          </div>
          <a v-if="modal.actionUrl" :href="modal.actionUrl" target="_blank" rel="noopener">
            <AppButton size="sm">Buka {{ modal.channelCode }} &rarr;</AppButton>
          </a>
        </div>
      </div>

      <div v-else-if="modal.method === 'otc'" class="space-y-3">
        <AppSelect
          id="checkout-otc"
          label="Pilih Gerai Retail"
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
              Kode {{ modal.channelCode }}
            </p>
            <p class="mt-1 font-mono text-lg font-extrabold text-slate-950">
              {{ busy ? "Membuat kode..." : modal.paymentCode || "Belum tersedia" }}
            </p>
          </div>
          <AppButton
            v-if="modal.paymentCode && !busy"
            variant="secondary"
            size="sm"
            @click="copyText(modal.paymentCode)"
          >
            Salin
          </AppButton>
        </div>
      </div>

      <div
        v-else-if="modal.method === 'polar'"
        class="rounded-none border border-slate-200 bg-surface p-4"
      >
        <p class="font-mono text-[10px] font-bold uppercase tracking-wider text-amber-700">
          Global Checkout · Polar.sh (USD)
        </p>
        <p class="mt-1.5 text-xs leading-relaxed text-slate-700">
          Untuk pengguna luar negeri. Mendukung Kartu Kredit/Debit global, Apple Pay, Google Pay,
          serta penanganan pajak internasional otomatis.
        </p>
        <div class="mt-3 flex flex-wrap items-center gap-3">
          <AppButton
            v-if="modal.checkoutUrl"
            size="sm"
            :loading="embedBusy"
            @click="openPolarEmbed(modal.checkoutUrl)"
          >
            Bayar via Polar.sh &rarr;
          </AppButton>
          <a
            v-if="modal.checkoutUrl"
            :href="modal.checkoutUrl"
            target="_blank"
            rel="noopener"
            class="font-mono text-[11px] font-bold text-amber-700 underline hover:text-slate-950"
          >
            Buka di tab baru &rarr;
          </a>
        </div>
      </div>

      <div v-else class="rounded-none border border-slate-200 bg-surface p-4">
        <p class="text-xs text-slate-700">
          {{
            modal.method === "card"
              ? "Pembayaran Kartu Kredit / Debit."
              : "Pembayaran cicilan Akulaku PayLater."
          }}
        </p>
        <a
          v-if="modal.checkoutUrl"
          :href="modal.checkoutUrl"
          target="_blank"
          rel="noopener"
          class="mt-3 inline-block"
        >
          <AppButton size="sm">Lanjutkan &rarr;</AppButton>
        </a>
      </div>
    </div>

    <div
      class="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-slate-200 pt-3 text-xs text-slate-600"
    >
      <span class="font-mono">{{ busy ? "Menghubungkan..." : "Status: Menunggu pembayaran" }}</span>
      <button
        v-if="modal.sandboxMode && modal.method !== 'polar'"
        type="button"
        :disabled="busy"
        @click="emit('simulate')"
        class="font-semibold text-amber-700 underline"
      >
        Simulasikan Bayar
      </button>
    </div>
  </div>
</template>
