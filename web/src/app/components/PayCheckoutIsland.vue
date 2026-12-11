<script setup lang="ts">
import { usePayCheckout } from "../composables/usePayCheckout";
import { useCheckoutBranding } from "../composables/useCheckoutBranding";
import { formatCurrency } from "../lib/api";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";
import AppInput from "./common/AppInput.vue";
import PayCouponField from "./PayCouponField.vue";
import PayPlanSelector from "./PayPlanSelector.vue";
import PaySuccessCard from "./PaySuccessCard.vue";

const {
  activeTestMode,
  ignoredTestParam,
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
const brandMeta = useCheckoutBranding(product);
</script>

<template>
  <div class="mx-auto max-w-lg sm:px-4 sm:py-10">
    <div class="border-b-2 border-slate-950 bg-surface sm:border-2 sm:wa-dialog-offset">
      <div
        v-if="brandMeta.brandColor"
        class="h-1.5 w-full border-b border-slate-950"
        :style="{ backgroundColor: brandMeta.brandColor }"
      ></div>
      <div class="p-5 sm:p-6">
        <div class="border-b-2 border-slate-950 pb-4">
          <div class="flex items-center justify-between gap-3">
            <div class="flex min-w-0 items-center gap-2.5">
              <img
                v-if="brandMeta.brandLogo"
                :src="brandMeta.brandLogo"
                :alt="brandMeta.brandName || product?.name || 'Logo'"
                class="h-8 w-8 shrink-0 border-2 border-slate-950 bg-white object-contain p-0.5"
              />
              <span
                class="truncate font-mono text-[11px] font-bold uppercase tracking-wider text-slate-700"
              >
                {{ brandMeta.brandName || product?.name || "Checkout" }}
              </span>
            </div>
            <AppBadge v-if="activeTestMode" tone="info">MODE TEST</AppBadge>
          </div>
          <h1 class="mt-2 text-lg font-extrabold tracking-tight text-slate-950">
            {{ product ? product.name : "Beli Lisensi Produk" }}
          </h1>
          <p v-if="product" class="mt-0.5 font-mono text-xs text-slate-600">
            {{ formattedTotal }}
            <span v-if="brandMeta.branding?.supportEmail">
              · {{ brandMeta.branding.supportEmail }}</span
            >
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
        </div>

        <PaySuccessCard
          v-else-if="issuedKey"
          :issuedKey="issuedKey"
          :email="email"
          :copied="copied"
          :successUrl="brandMeta.branding?.checkoutSuccessUrl"
          :businessName="brandMeta.brandName || product?.name"
          @copy="handleCopyKey"
        />

        <form v-else @submit.prevent="submitCheckout" class="mt-5 space-y-4 text-sm">
          <div
            v-if="activeTestMode"
            class="border-2 border-slate-950 bg-amber-300 px-3 py-2 text-xs font-semibold text-slate-950"
          >
            Mode <strong>Test</strong> aktif: pembayaran disimulasikan dan lisensi uji diterbitkan
            secara instan.
          </div>
          <div
            v-else-if="ignoredTestParam"
            class="border-2 border-slate-950 bg-slate-50 px-3 py-2 text-[11px] font-medium text-slate-800"
          >
            Parameter <code>?test=1</code> diabaikan karena produk ini berstatus
            <strong>LIVE</strong> dan sesi bukan pemilik produk.
          </div>

          <PayPlanSelector
            v-if="product?.prices?.length"
            :prices="product.prices"
            :selectedPriceId="selectedPriceId"
            :currency="currency"
            @update:selectedPriceId="(v) => (selectedPriceId = v)"
            @update:currency="(v) => (currency = v)"
          />

          <AppInput
            v-if="selectedPlan?.pricingModel === 'pwyw'"
            id="chk-pwyw"
            v-model="customAmount"
            type="number"
            :label="`Nominal Pilihan Anda (${currency})`"
            mono
          />

          <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
            <div class="sm:col-span-2">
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

          <div class="space-y-1 border-t-2 border-slate-950 pt-3 font-mono text-xs text-slate-600">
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
            class="rounded-none border-2 border-slate-950 bg-rose-50 p-3 text-rose-700"
          >
            {{ error }}
          </div>

          <div
            class="max-sm:sticky max-sm:bottom-0 max-sm:z-20 max-sm:-mx-5 max-sm:border-t-2 max-sm:border-slate-950 max-sm:bg-surface/95 max-sm:px-5 max-sm:pt-3 max-sm:pb-[calc(0.75rem+env(safe-area-inset-bottom))] max-sm:backdrop-blur-md"
          >
            <AppButton type="submit" block :loading="busy" :style="brandMeta.primaryBtnStyle">
              {{ activeTestMode ? `Simulasi Bayar ${formattedTotal}` : `Bayar ${formattedTotal}` }}
            </AppButton>
          </div>
        </form>

        <div
          class="mt-5 flex flex-wrap items-center justify-between gap-2 border-t-2 border-slate-950 pt-3 text-[11px] text-slate-600"
        >
          <span>Pembayaran diproses oleh Tertaut</span>
          <a
            v-if="brandMeta.branding?.websiteUrl"
            :href="brandMeta.branding.websiteUrl"
            target="_blank"
            rel="noopener"
            class="font-semibold text-slate-700 underline"
          >
            {{ brandMeta.brandName || "Website Resmi" }}
          </a>
        </div>
        <p v-if="brandMeta.branding?.invoiceFooter" class="mt-1.5 text-[11px] text-slate-500">
          {{ brandMeta.branding.invoiceFooter }}
        </p>
      </div>
    </div>
  </div>
</template>
