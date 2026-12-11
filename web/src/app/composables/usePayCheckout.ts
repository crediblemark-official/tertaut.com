import { computed, onMounted, ref, watch } from "vue";
import { copyText, extractApiError, formatCurrency } from "../lib/api";
import {
  type CheckoutProductMeta,
  type ProductPriceItem,
  computeCheckoutUnitAmount,
  parsePayQueryParams,
  pickInitialPlan,
  resolvePlanDefaults,
} from "../lib/payCheckoutTypes";
import {
  fetchCheckoutProductMeta,
  processCheckoutSession,
  resolveCustomDomainAppId,
  validateCheckoutCoupon,
} from "../lib/payCheckoutApi";
export type { CheckoutProductMeta, ProductPriceItem };

export function usePayCheckout() {
  const appId = ref("");
  const isTestMode = ref(false);
  const product = ref<CheckoutProductMeta | null>(null);
  const selectedPriceId = ref<string>("");
  const currency = ref<"IDR" | "USD">("IDR");
  const quantity = ref(1);
  const customAmount = ref<number>(100000);
  const couponCode = ref("");
  const appliedCoupon = ref<{
    code: string;
    listAmount: number;
    discountAmount: number;
    finalAmount: number;
  } | null>(null);
  const couponError = ref("");
  const validatingCoupon = ref(false);

  const loadingProduct = ref(true);
  const loadError = ref("");
  const email = ref("");
  const method = ref<"qris" | "va" | "card">("qris");
  const busy = ref(false);
  const error = ref("");
  const issuedKey = ref("");
  const copied = ref(false);

  async function fetchProductMeta(targetAppId: string, preferredPriceId = "") {
    loadingProduct.value = true;
    loadError.value = "";
    try {
      const data = await fetchCheckoutProductMeta(targetAppId);
      product.value = data;
      const prices = data.prices || [];
      const chosen = pickInitialPlan(prices, preferredPriceId);
      if (chosen) selectedPriceId.value = chosen.id;
      const defs = resolvePlanDefaults(chosen, data.currency);
      currency.value = defs.currency;
      method.value = defs.method;
      if (defs.customAmount !== null) customAmount.value = defs.customAmount;
    } catch (e: any) {
      loadError.value = extractApiError(e?.message, "Produk checkout tidak ditemukan");
    } finally {
      loadingProduct.value = false;
    }
  }

  onMounted(async () => {
    const q = parsePayQueryParams(window.location.search);
    isTestMode.value = q.isTestMode;
    const resolvedAppId = q.appId || (await resolveCustomDomainAppId());
    appId.value = resolvedAppId;
    if (!resolvedAppId) {
      loadingProduct.value = false;
      loadError.value = "Parameter produk (?app=...) tidak ditemukan pada tautan checkout.";
      return;
    }
    await fetchProductMeta(resolvedAppId, q.priceId);
  });

  const selectedPlan = computed<ProductPriceItem | null>(() => {
    const prices = product.value?.prices || [];
    return prices.find((p) => p.id === selectedPriceId.value) || null;
  });

  watch(currency, (cur) => {
    if (cur === "USD") method.value = "card";
    else if (method.value === "card") method.value = "qris";
    appliedCoupon.value = null;
  });

  watch([selectedPriceId, quantity, customAmount], () => {
    appliedCoupon.value = null;
  });

  const baseUnitAmount = computed(() =>
    computeCheckoutUnitAmount(product.value, selectedPlan.value, currency.value, customAmount.value)
  );

  const subtotalAmount = computed(() => baseUnitAmount.value * Math.max(1, quantity.value));
  const formattedTotal = computed(() =>
    formatCurrency(
      appliedCoupon.value ? appliedCoupon.value.finalAmount : subtotalAmount.value,
      currency.value
    )
  );

  async function applyCoupon() {
    if (!couponCode.value.trim() || !appId.value) return;
    validatingCoupon.value = true;
    couponError.value = "";
    try {
      const res = await validateCheckoutCoupon({
        appId: appId.value,
        priceId: selectedPriceId.value || undefined,
        code: couponCode.value.trim(),
        currency: currency.value,
        quantity: quantity.value,
        customAmount: selectedPlan.value?.pricingModel === "pwyw" ? customAmount.value : undefined,
      });
      appliedCoupon.value = {
        code: res.code,
        listAmount: res.listAmount,
        discountAmount: res.discountAmount,
        finalAmount: res.finalAmount,
      };
    } catch (e: any) {
      appliedCoupon.value = null;
      couponError.value = extractApiError(e?.message, "Kupon tidak valid");
    } finally {
      validatingCoupon.value = false;
    }
  }

  function removeCoupon() {
    appliedCoupon.value = null;
    couponCode.value = "";
    couponError.value = "";
  }

  const activeTestMode = computed(() => {
    if (!product.value) return isTestMode.value;
    return Boolean(
      product.value.effectiveTestMode || (isTestMode.value && product.value.canTestCheckout)
    );
  });
  const ignoredTestParam = computed(() =>
    Boolean(isTestMode.value && product.value && !product.value.canTestCheckout)
  );

  async function submitCheckout() {
    if (!email.value.trim() || !appId.value) return;
    busy.value = true;
    error.value = "";
    try {
      const result = await processCheckoutSession({
        appId: appId.value,
        customerEmail: email.value.trim(),
        paymentMethod: method.value,
        priceId: selectedPriceId.value || undefined,
        currency: currency.value,
        quantity: quantity.value,
        customAmount: selectedPlan.value?.pricingModel === "pwyw" ? customAmount.value : undefined,
        couponCode: appliedCoupon.value?.code || undefined,
        testMode: activeTestMode.value || undefined,
      });
      if (result.redirectUrl) {
        window.location.href = result.redirectUrl;
        return;
      }
      issuedKey.value = result.licenseKey;
    } catch (e: any) {
      error.value = extractApiError(e?.message, "Gagal memproses pembayaran");
    } finally {
      busy.value = false;
    }
  }

  async function handleCopyKey() {
    if (!issuedKey.value) return;
    if (await copyText(issuedKey.value)) {
      copied.value = true;
      setTimeout(() => (copied.value = false), 1500);
    }
  }

  return {
    isTestMode,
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
  };
}
