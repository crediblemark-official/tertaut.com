<script setup lang="ts">
import { usePayCheckout } from "../composables/usePayCheckout";
import { formatCurrency } from "../lib/api";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";
import AppInput from "./common/AppInput.vue";
import PayCouponField from "./PayCouponField.vue";
import PaySuccessCard from "./PaySuccessCard.vue";

const {
  isTestMode,
  product,
  selectedPriceId,
  selectedPlan,
  currency,
  quantity,
  customAmount,
  couponCode,
  appliedCoupon,
  couponError,
  validatingCoupon,
  loadingProduct,
  loadError,
  email,
  method,
  busy,
  error,
  issuedKey,
  copied,
  subtotalAmount,
  formattedTotal,
  applyCoupon,
  removeCoupon,
  submitCheckout,
  handleCopyKey,
} = usePayCheckout();
</script>

<template>
  <div class="mx-auto max-w-lg sm:px-4 sm:py-12">
    <div class="border-y-2 border-slate-950 bg-surface p-5 sm:border-2 sm:p-6 sm:wa-dialog-offset">
      <div class="border-b-2 border-slate-950 pb-4">
        <div class="flex items-center justify-between gap-2">
          <span class="font-mono text-[11px] font-semibold uppercase tracking-wider text-slate-600">
            {{ product?.vendorBranding?.businessName || "Tertaut Hosted Checkout" }}
          </span>
          <AppBadge v-if="isTestMode || product?.sandboxMode" tone="info">MODE TEST</AppBadge>
        </div>
        <h1 class="mt-1.5 text-lg font-extrabold tracking-tight text-slate-950">
          {{ product ? product.name : "Beli Lisensi Produk" }}
        </h1>
        <p v-if="product" class="mt-0.5 font-mono text-xs text-slate-600">
          {{ formattedTotal }} · {{ product.appId }}
          <span v-if="product?.vendorBranding?.supportEmail">
            · Support: {{ product.vendorBranding.supportEmail }}
          </span>
        </p>
        <p v-if="product?.vendorBranding?.invoiceFooter" class="mt-1 text-[11px] text-slate-500">
          {{ product.vendorBranding.invoiceFooter }}
        </p>
      </div>

      <div v-if="loadingProduct" class="py-10 text-center text-xs text-slate-600">
        Memuat informasi produk...
      </div>

      <div
        v-else-if="loadError"
        class="mt-6 border-2 border-slate-950 bg-rose-50 p-4 text-xs text-rose-800"
      >
        <p class="font-semibold">Checkout Tidak Tersedia</p>
        <p class="mt-1">{{ loadError }}</p>
        <a href="/" class="mt-3 inline-block font-semibold underline">Kembali ke Beranda</a>
      </div>

      <PaySuccessCard
        v-else-if="issuedKey"
        :issuedKey="issuedKey"
        :email="email"
        :copied="copied"
        @copy="handleCopyKey"
      />

      <form v-else @submit.prevent="submitCheckout" class="mt-6 space-y-4 text-xs">
        <div
          v-if="isTestMode || product?.sandboxMode"
          class="border-2 border-slate-950 bg-amber-300 px-3 py-2 text-xs font-semibold text-slate-950"
        >
          Mode <strong>Test</strong> aktif: pembayaran disimulasikan dan lisensi uji diterbitkan
          secara instan.
        </div>

        <div v-if="product?.prices?.length" class="space-y-2">
          <div class="flex items-center justify-between">
            <span class="font-semibold text-slate-800">Pilih Paket</span>
            <div class="inline-flex overflow-hidden border-2 border-slate-950">
              <button
                type="button"
                @click="currency = 'IDR'"
                :class="
                  currency === 'IDR'
                    ? 'bg-amber-400 font-bold text-slate-950'
                    : 'bg-surface text-slate-600'
                "
                class="min-h-[44px] px-3 font-mono text-xs sm:min-h-[36px]"
              >
                IDR
              </button>
              <button
                type="button"
                @click="currency = 'USD'"
                :class="
                  currency === 'USD'
                    ? 'bg-amber-400 font-bold text-slate-950'
                    : 'bg-surface text-slate-600'
                "
                class="min-h-[44px] border-l-2 border-slate-950 px-3 font-mono text-xs sm:min-h-[36px]"
              >
                USD
              </button>
            </div>
          </div>

          <div class="divide-y-2 divide-slate-950 border-2 border-slate-950">
            <button
              v-for="p in product.prices"
              :key="p.id"
              type="button"
              @click="selectedPriceId = p.id"
              class="flex min-h-[48px] w-full items-center justify-between p-3.5 text-left transition"
              :class="
                selectedPriceId === p.id
                  ? 'bg-amber-50/70 font-medium'
                  : 'bg-surface hover:bg-slate-50'
              "
            >
              <div>
                <div class="font-bold text-slate-950">{{ p.name }}</div>
                <div class="mt-0.5 font-mono text-[11px] text-slate-600">
                  {{ p.maxSeats }} perangkat · {{ p.licenseType }}
                  <span v-if="p.creditsGrant"> · +{{ p.creditsGrant }} kredit</span>
                </div>
              </div>
              <div class="font-mono font-bold text-slate-950">
                {{
                  p.pricingModel === "pwyw"
                    ? "PWYW"
                    : formatCurrency(currency === "USD" ? p.amountUsdCents : p.amountIdr, currency)
                }}
              </div>
            </button>
          </div>
        </div>

        <AppInput
          v-if="selectedPlan?.pricingModel === 'pwyw'"
          id="chk-pwyw"
          v-model="customAmount"
          type="number"
          :label="`Nominal Pilihan Anda (${currency})`"
          mono
        />

        <div class="grid grid-cols-3 gap-3">
          <div class="col-span-2">
            <AppInput
              id="chk-email"
              v-model="email"
              type="email"
              label="Email Pembeli"
              placeholder="nama@perusahaan.com"
              required
            />
          </div>
          <AppInput id="chk-qty" v-model="quantity" type="number" label="Jumlah" mono />
        </div>

        <PayCouponField
          :couponCode="couponCode"
          :appliedCoupon="appliedCoupon"
          :couponError="couponError"
          :validating="validatingCoupon"
          :currency="currency"
          @update:couponCode="(v) => (couponCode = v)"
          @apply="applyCoupon"
          @remove="removeCoupon"
        />

        <div>
          <span class="mb-1.5 block font-semibold text-slate-700">Metode Pembayaran</span>
          <div class="grid grid-cols-3 gap-2">
            <AppButton
              v-for="m in [
                { id: 'qris', label: 'QRIS', cur: 'IDR' },
                { id: 'va', label: 'VA Bank', cur: 'IDR' },
                { id: 'card', label: 'Card (USD)', cur: 'USD' },
              ] as const"
              :key="m.id"
              :variant="method === m.id ? 'accent' : 'secondary'"
              size="sm"
              @click="
                method = m.id;
                currency = m.cur;
              "
            >
              {{ m.label }}
            </AppButton>
          </div>
        </div>

        <div class="space-y-1 border-t border-slate-200 pt-3 font-mono text-xs text-slate-600">
          <div class="flex justify-between">
            <span>Subtotal</span>
            <span>{{ formatCurrency(subtotalAmount, currency) }}</span>
          </div>
          <div v-if="appliedCoupon" class="flex justify-between text-emerald-700">
            <span>Diskon ({{ appliedCoupon.code }})</span>
            <span>-{{ formatCurrency(appliedCoupon.discountAmount, currency) }}</span>
          </div>
          <div class="flex justify-between pt-1 text-sm font-bold text-slate-950">
            <span>Total</span>
            <span>{{ formattedTotal }}</span>
          </div>
        </div>

        <div
          v-if="error"
          role="alert"
          class="rounded-lg border border-rose-200 bg-rose-50 p-3 text-rose-700"
        >
          {{ error }}
        </div>

        <AppButton type="submit" block :loading="busy">
          {{
            isTestMode || product?.sandboxMode
              ? `Simulasi Bayar ${formattedTotal}`
              : `Bayar ${formattedTotal}`
          }}
        </AppButton>
      </form>
    </div>
  </div>
</template>
