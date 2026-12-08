<script setup lang="ts">
import { computed } from "vue";
import { usePlanCheckout } from "../../composables/usePlanCheckout";
import AccountBillingTab from "./orders/AccountBillingTab.vue";
import OrdersTab from "./orders/OrdersTab.vue";
import PayoutTab from "./orders/PayoutTab.vue";
import PlanCheckoutModal from "./PlanCheckoutModal.vue";

const props = defineProps<{
  tab: "orders" | "payout" | "account";
  products?: any[];
  licenses: any[];
  connectors: any[];
  ledgerEntries?: any[];
  payoutSummary?: any;
  accountPlan?: any;
  userEmail?: string;
  emailVerified?: boolean;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  planUpdated: [];
  openProduct: [appId: string];
}>();

const productNameById = computed(() => {
  const map: Record<string, string> = {};
  for (const p of props.products || []) map[p.id] = p.name;
  return map;
});

const {
  switchingPlan,
  checkoutModal,
  checkoutBusy,
  ewalletPhone,
  closeCheckoutModal,
  startPlanCheckout,
  simulateModalPayment,
  selectPlan,
} = usePlanCheckout(
  (m, v) => emit("toast", m, v),
  () => emit("planUpdated")
);
</script>

<template>
  <OrdersTab
    v-if="tab === 'orders'"
    :licenses="licenses"
    :productNameById="productNameById"
    @toast="(m, v) => emit('toast', m, v)"
    @openProduct="(id) => emit('openProduct', id)"
  />

  <PayoutTab
    v-else-if="tab === 'payout'"
    :connectors="connectors"
    :ledgerEntries="ledgerEntries"
    :payoutSummary="payoutSummary"
    @toast="(m, v) => emit('toast', m, v)"
    @planUpdated="emit('planUpdated')"
  />

  <section v-else>
    <AccountBillingTab
      :accountPlan="accountPlan"
      :userEmail="userEmail"
      :emailVerified="emailVerified"
      :switchingPlan="switchingPlan"
      @selectPlan="selectPlan"
    />

    <PlanCheckoutModal
      :modal="checkoutModal"
      :busy="checkoutBusy"
      v-model:ewalletPhone="ewalletPhone"
      @close="closeCheckoutModal"
      @selectMethod="startPlanCheckout"
      @simulate="simulateModalPayment"
    />
  </section>
</template>
