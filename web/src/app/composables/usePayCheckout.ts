import { computed, onMounted, ref, watch } from "vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../lib/api";

export interface ProductPriceItem {
  id: string;
  name: string;
  pricingModel: string;
  billingInterval?: string | null;
  amountIdr: number;
  amountUsdCents: number;
  minAmountIdr?: number | null;
  licenseType: string;
  maxSeats: number;
  maintenanceDays?: number | null;
  creditsGrant?: number | null;
}

export interface CheckoutProductMeta {
  appId: string;
  name: string;
  slug: string;
  priceCents: number;
  currency: string;
  sandboxMode: boolean;
  enabledProviders: string[];
  prices: ProductPriceItem[];
  vendorBranding?: {
    businessName?: string;
    supportEmail?: string;
    websiteUrl?: string;
    invoiceFooter?: string;
  } | null;
}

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
      const data = await apiJson<CheckoutProductMeta>(
        `/v1/checkout/product/${encodeURIComponent(targetAppId)}`
      );
      product.value = data;
      const prices = data.prices || [];
      if (prices.length > 0) {
        const matched = preferredPriceId ? prices.find((p) => p.id === preferredPriceId) : null;
        const chosen = matched || prices[0];
        selectedPriceId.value = chosen.id;
        if (chosen.amountIdr <= 0 && chosen.amountUsdCents > 0) {
          currency.value = "USD";
          method.value = "card";
        } else {
          currency.value = "IDR";
          method.value = "qris";
        }
        if (chosen.pricingModel === "pwyw") {
          customAmount.value = chosen.minAmountIdr || chosen.amountIdr || 50000;
        }
      } else if (data.currency === "USD") {
        currency.value = "USD";
        method.value = "card";
      }
    } catch (e: any) {
      loadError.value = extractApiError(e?.message, "Produk checkout tidak ditemukan");
    } finally {
      loadingProduct.value = false;
    }
  }

  onMounted(async () => {
    const params = new URLSearchParams(window.location.search);
    const qApp = (params.get("app") || params.get("appId") || "").trim();
    const qPrice = (params.get("price") || "").trim();
    const qTest = (params.get("test") || params.get("testMode") || params.get("mode") || "")
      .trim()
      .toLowerCase();
    isTestMode.value = qTest === "1" || qTest === "true" || qTest === "test";
    appId.value = qApp;
    if (!qApp) {
      loadingProduct.value = false;
      loadError.value = "Parameter produk (?app=...) tidak ditemukan pada tautan checkout.";
      return;
    }
    await fetchProductMeta(qApp, qPrice);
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

  const baseUnitAmount = computed(() => {
    if (!product.value) return 0;
    if (!selectedPlan.value) return product.value.priceCents;
    if (selectedPlan.value.pricingModel === "pwyw") return Math.max(0, customAmount.value || 0);
    return currency.value === "USD"
      ? selectedPlan.value.amountUsdCents
      : selectedPlan.value.amountIdr;
  });

  const subtotalAmount = computed(() => baseUnitAmount.value * Math.max(1, quantity.value));
  const finalAmount = computed(() =>
    appliedCoupon.value ? appliedCoupon.value.finalAmount : subtotalAmount.value
  );
  const formattedTotal = computed(() => formatCurrency(finalAmount.value, currency.value));

  async function applyCoupon() {
    if (!couponCode.value.trim() || !appId.value) return;
    validatingCoupon.value = true;
    couponError.value = "";
    try {
      const res = await apiJson<any>("/v1/checkout/validate-coupon", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          appId: appId.value,
          priceId: selectedPriceId.value || undefined,
          code: couponCode.value.trim(),
          currency: currency.value,
          quantity: quantity.value,
          customAmount:
            selectedPlan.value?.pricingModel === "pwyw" ? customAmount.value : undefined,
        }),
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

  async function submitCheckout() {
    if (!email.value.trim() || !appId.value) return;
    busy.value = true;
    error.value = "";
    try {
      const payload = {
        appId: appId.value,
        customerEmail: email.value.trim(),
        paymentMethod: method.value,
        priceId: selectedPriceId.value || undefined,
        currency: currency.value,
        quantity: quantity.value,
        customAmount: selectedPlan.value?.pricingModel === "pwyw" ? customAmount.value : undefined,
        couponCode: appliedCoupon.value?.code || undefined,
        testMode: isTestMode.value || undefined,
      };
      const session = await apiJson<any>("/v1/checkout/session", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
      });
      if (session.mode === "live" && session.checkoutUrl) {
        window.location.href = session.checkoutUrl;
        return;
      }
      if (session.mode === "sandbox") {
        const completed = await apiJson<any>("/v1/checkout/complete", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(payload),
        });
        issuedKey.value = completed.licenseKey || "";
        return;
      }
      throw new Error("Mode checkout tidak didukung");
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
