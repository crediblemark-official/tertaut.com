<script setup lang="ts">
import type { PlanCheckoutModalState } from "../../composables/usePlanCheckout";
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

const emit = defineEmits<{
  close: [];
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
  <BottomSheet :open="Boolean(modal?.open)" maxWidth="3xl" @close="emit('close')">
    <template #header>
      <div class="flex items-center gap-2.5">
        <BrandLogo :size="22" />
        <AppBadge v-if="modal?.sandboxMode" tone="warning">TEST</AppBadge>
      </div>
    </template>

    <div v-if="modal" class="p-5 text-xs max-sm:p-4">
      <div
        v-if="modal.paid"
        class="my-4 rounded-none border-2 border-slate-950 bg-emerald-100 p-6 text-center wa-cta-offset"
      >
        <p class="text-base font-extrabold text-slate-950">Pembayaran Diterima!</p>
        <p class="mt-1 text-xs text-slate-800">
          Paket <strong>{{ modal.label }}</strong> sudah aktif pada akun Anda.
        </p>
        <AppButton class="mt-4" @click="emit('close')">Selesai</AppButton>
      </div>

      <div v-else class="grid grid-cols-1 gap-5 md:grid-cols-12">
        <div class="flex flex-col gap-3.5 md:col-span-5">
          <div class="rounded-none border-2 border-slate-950 bg-slate-50 px-4 py-3">
            <p class="font-mono text-[10px] font-bold uppercase tracking-wider text-amber-700">
              Upgrade Langganan
            </p>
            <h3 class="mt-0.5 text-sm font-bold text-slate-950">{{ modal.label }}</h3>
            <div class="mt-2.5 flex items-baseline justify-between border-t border-slate-200 pt-2">
              <span class="font-mono text-[10px] text-slate-600">Total Tagihan</span>
              <span class="font-mono text-base font-bold text-slate-950">
                {{
                  modal.method === "polar" && modal.amountUsdCents
                    ? formatCurrency(modal.amountUsdCents, "USD")
                    : formatCurrency(modal.amountIdr, "IDR")
                }}
              </span>
            </div>
          </div>

          <div class="grid grid-cols-2 border-2 border-slate-950 bg-surface">
            <button
              type="button"
              :disabled="busy"
              @click="
                modal.method !== 'polar' ? null : emit('selectMethod', modal.planTier, 'qris')
              "
              class="min-h-[40px] px-3 py-2 font-mono text-[11px] font-extrabold uppercase tracking-wider transition"
              :class="
                modal.method !== 'polar'
                  ? 'bg-slate-950 text-white'
                  : 'text-slate-700 hover:bg-amber-50'
              "
            >
              Lokal (IDR)
            </button>
            <button
              type="button"
              :disabled="busy"
              @click="
                modal.method === 'polar' ? null : emit('selectMethod', modal.planTier, 'polar')
              "
              class="min-h-[40px] border-l-2 border-slate-950 px-3 py-2 font-mono text-[11px] font-extrabold uppercase tracking-wider transition"
              :class="
                modal.method === 'polar'
                  ? 'bg-slate-950 text-white'
                  : 'text-slate-700 hover:bg-amber-50'
              "
            >
              Global (USD)
            </button>
          </div>

          <div v-if="modal.method !== 'polar'" class="grid grid-cols-2 gap-2 md:grid-cols-1">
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
                {{ m.id === "otc" && modal.amountIdr > 5_000_000 ? "Maks. Rp 5.000.000" : m.sub }}
              </span>
            </button>
          </div>

          <div
            v-else
            class="rounded-none border-2 border-slate-950 bg-amber-50/60 p-3 text-xs leading-relaxed text-slate-700"
          >
            <p class="font-mono text-[10px] font-bold uppercase tracking-wider text-amber-800">
              Merchant of Record Global
            </p>
            <p class="mt-1">
              Tagihan diproses dalam USD via <strong>Polar.sh</strong> (Visa/Mastercard, Apple Pay,
              Google Pay, &amp; pajak internasional otomatis).
            </p>
          </div>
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
  </BottomSheet>
</template>
