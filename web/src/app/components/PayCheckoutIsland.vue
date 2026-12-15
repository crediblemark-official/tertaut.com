<script setup lang="ts">
import { useI18n } from "../composables/useI18n";
import { usePayCheckout } from "../composables/usePayCheckout";
import { useCheckoutBranding } from "../composables/useCheckoutBranding";
import { formatCurrency } from "../lib/api";
import { VA_BANKS } from "../lib/planCheckoutTypes";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";
import AppInput from "./common/AppInput.vue";
import PayCouponField from "./PayCouponField.vue";
import PayLivePaymentBox from "./PayLivePaymentBox.vue";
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
  bankCode,
  busy,
  error,
  issuedKey,
  livePayment,
  stopPolling,
  copied,
  subtotalAmount,
  formattedTotal,
  applyCoupon,
  removeCoupon,
  submitCheckout,
  handleCopyKey,
} = usePayCheckout();
const { t } = useI18n();
const brandMeta = useCheckoutBranding(product);
</script>

<template>
  <div
    class="flex min-h-[100dvh] flex-col bg-surface sm:mx-auto sm:block sm:min-h-0 sm:max-w-lg sm:bg-transparent sm:px-4 sm:py-10"
  >
    <div
      class="flex flex-1 flex-col bg-surface sm:flex-none sm:border-2 sm:border-slate-950 sm:wa-dialog-offset"
    >
      <div
        v-if="brandMeta.brandColor"
        class="h-1.5 w-full border-b border-slate-950"
        :style="{ backgroundColor: brandMeta.brandColor }"
      ></div>
      <div
        class="sticky top-0 z-10 border-b-2 border-slate-950 bg-surface/95 px-4 py-3 backdrop-blur-md sm:static sm:bg-transparent sm:px-6 sm:pt-5 sm:pb-4"
      >
        <div class="flex items-center justify-between gap-3">
          <div class="flex min-w-0 items-center gap-2.5">
            <img
              v-if="brandMeta.brandLogo"
              :src="brandMeta.brandLogo"
              :alt="brandMeta.brandName || product?.name || 'Logo'"
              class="h-7 w-7 shrink-0 border-2 border-slate-950 bg-white object-contain p-0.5"
            />
            <h1 class="truncate text-base font-extrabold tracking-tight text-slate-950">
              {{ product ? product.name : t("pay.titleFallback") }}
            </h1>
            <AppBadge v-if="activeTestMode" tone="info">{{ t("pay.testBadge") }}</AppBadge>
          </div>
          <span v-if="product" class="shrink-0 font-mono text-sm font-extrabold text-slate-950">
            {{ formattedTotal }}
          </span>
        </div>
      </div>

      <div
        v-if="loadingProduct"
        class="flex-1 px-4 py-12 text-center text-xs text-slate-600 sm:px-6"
      >
        {{ t("pay.loading") }}
      </div>

      <div
        v-else-if="loadError"
        class="m-4 border-2 border-slate-950 bg-rose-50 p-4 text-xs text-rose-800 sm:m-6"
      >
        <p class="font-semibold">{{ t("pay.unavailable") }}</p>
        <p class="mt-1">{{ loadError }}</p>
      </div>

      <div v-else-if="issuedKey" class="flex-1 px-4 py-5 sm:px-6">
        <PaySuccessCard
          :issuedKey="issuedKey"
          :email="email"
          :copied="copied"
          :successUrl="brandMeta.branding?.checkoutSuccessUrl"
          :businessName="brandMeta.brandName || product?.name"
          @copy="handleCopyKey"
        />
      </div>

      <div v-else-if="livePayment" class="flex-1 px-4 py-5 sm:px-6">
        <PayLivePaymentBox
          :payment="livePayment"
          @cancel="
            stopPolling();
            livePayment = null;
          "
        />
      </div>

      <form
        v-else
        @submit.prevent="submitCheckout"
        class="flex flex-1 flex-col justify-between text-sm"
      >
        <div class="space-y-4 px-4 py-4 sm:px-6 sm:pt-5 sm:pb-4">
          <div
            v-if="activeTestMode"
            class="border-2 border-slate-950 bg-amber-300 px-3 py-2 text-xs font-semibold text-slate-950"
          >
            {{ t("pay.testNotice") }}
          </div>
          <div
            v-else-if="ignoredTestParam"
            class="border-2 border-slate-950 bg-slate-50 px-3 py-2 text-[11px] font-medium text-slate-800"
          >
            {{ t("pay.ignoredTest") }}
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
            :label="t('pay.customAmount', { currency })"
            mono
          />

          <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
            <div class="sm:col-span-2">
              <AppInput
                id="chk-email"
                v-model="email"
                type="email"
                :label="t('pay.emailLabel')"
                placeholder="nama@perusahaan.com"
                required
              />
            </div>
            <AppInput
              id="chk-qty"
              v-model="quantity"
              type="number"
              :label="t('pay.qtyLabel')"
              mono
            />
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
            <span class="mb-1.5 block font-semibold text-slate-700">{{
              t("pay.methodLabel")
            }}</span>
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
            <div v-if="method === 'va'" class="mt-2.5 grid grid-cols-3 gap-1.5 sm:grid-cols-4">
              <AppButton
                v-for="b in VA_BANKS"
                :key="b.code"
                :variant="bankCode === b.code ? 'primary' : 'secondary'"
                size="sm"
                @click="bankCode = b.code"
              >
                {{ b.code }}
              </AppButton>
            </div>
          </div>

          <div
            v-if="error"
            role="alert"
            class="rounded-none border-2 border-slate-950 bg-rose-50 p-3 text-rose-700"
          >
            {{ error }}
          </div>
        </div>

        <div
          class="sticky bottom-0 z-20 space-y-3 border-t-2 border-slate-950 bg-surface/95 px-4 pt-3 pb-[calc(0.875rem+env(safe-area-inset-bottom))] backdrop-blur-md sm:static sm:bg-transparent sm:px-6 sm:pt-4 sm:pb-5"
        >
          <div class="space-y-1 font-mono text-xs text-slate-600">
            <div class="flex justify-between">
              <span>{{ t("pay.subtotal") }}</span>
              <span>{{ formatCurrency(subtotalAmount, currency) }}</span>
            </div>
            <div v-if="appliedCoupon" class="flex justify-between text-emerald-700">
              <span>{{ t("pay.discount", { code: appliedCoupon.code }) }}</span>
              <span>-{{ formatCurrency(appliedCoupon.discountAmount, currency) }}</span>
            </div>
            <div class="flex justify-between pt-1 text-sm font-bold text-slate-950">
              <span>{{ t("pay.total") }}</span>
              <span>{{ formattedTotal }}</span>
            </div>
          </div>
          <AppButton type="submit" block :loading="busy" :style="brandMeta.primaryBtnStyle">
            {{
              activeTestMode
                ? t("pay.simPay", { amount: formattedTotal })
                : t("pay.pay", { amount: formattedTotal })
            }}
          </AppButton>
          <div
            class="flex flex-wrap items-center justify-center gap-2 pt-0.5 text-center text-[11px] text-slate-500"
          >
            <span>{{
              t("pay.processedBy", { provider: currency === "USD" ? "Polar.sh" : "Xendit" })
            }}</span>
            <a
              v-if="brandMeta.branding?.websiteUrl"
              :href="brandMeta.branding.websiteUrl"
              target="_blank"
              rel="noopener"
              class="font-semibold text-slate-700 underline"
            >
              {{ brandMeta.brandName || t("pay.officialSite") }}
            </a>
          </div>
          <p
            v-if="brandMeta.branding?.invoiceFooter"
            class="text-center text-[11px] text-slate-500"
          >
            {{ brandMeta.branding.invoiceFooter }}
          </p>
        </div>
      </form>
    </div>
  </div>
</template>
