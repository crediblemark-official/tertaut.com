import { ref, type Ref } from "vue";
import { extractApiError } from "../lib/api";
import { validateCheckoutCoupon } from "../lib/payCheckoutApi";
import type { ProductPriceItem } from "../lib/payCheckoutTypes";

export interface AppliedCoupon {
  code: string;
  listAmount: number;
  discountAmount: number;
  finalAmount: number;
}

export function usePayCoupon(deps: {
  appId: Ref<string>;
  selectedPriceId: Ref<string>;
  selectedPlan: Ref<ProductPriceItem | null>;
  currency: Ref<"IDR" | "USD">;
  quantity: Ref<number>;
  customAmount: Ref<number>;
}) {
  const couponCode = ref("");
  const appliedCoupon = ref<AppliedCoupon | null>(null);
  const couponError = ref("");
  const validatingCoupon = ref(false);

  async function applyCoupon() {
    if (!couponCode.value.trim() || !deps.appId.value) return;
    validatingCoupon.value = true;
    couponError.value = "";
    try {
      const res = await validateCheckoutCoupon({
        appId: deps.appId.value,
        priceId: deps.selectedPriceId.value || undefined,
        code: couponCode.value.trim(),
        currency: deps.currency.value,
        quantity: deps.quantity.value,
        customAmount:
          deps.selectedPlan.value?.pricingModel === "pwyw" ? deps.customAmount.value : undefined,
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

  return { couponCode, appliedCoupon, couponError, validatingCoupon, applyCoupon, removeCoupon };
}
