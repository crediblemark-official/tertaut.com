import { computed, watch, type Ref } from "vue";
import {
  type CheckoutProductMeta,
  resolveCheckoutBranding,
  syncCheckoutDocumentMeta,
} from "../lib/payCheckoutTypes";

/** Vendor whitelabel branding for /pay/: logo, name, brand color, tab title, and favicon. */
export function useCheckoutBranding(product: Ref<CheckoutProductMeta | null>) {
  const brandMeta = computed(() => resolveCheckoutBranding(product.value));
  watch(
    brandMeta,
    (meta) => syncCheckoutDocumentMeta(product.value, meta.brandName, meta.brandLogo),
    { immediate: true }
  );
  return brandMeta;
}
