<script setup lang="ts">
import { usePlanCheckout } from "../../composables/usePlanCheckout";
import AccountBillingTab from "./orders/AccountBillingTab.vue";
import PayoutTab from "./orders/PayoutTab.vue";
import PlanCheckoutModal from "./PlanCheckoutModal.vue";

defineProps<{
  tab: "payout" | "account";
  products?: any[];
  ledgerEntries?: any[];
  payoutSummary?: any;
  accountPlan?: any;
  userEmail?: string;
  emailVerified?: boolean;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  planUpdated: [];
}>();

const {
  switchingPlan,
  checkoutModal,
  checkoutBusy,
  ewalletPhone,
  closeCheckoutModal,
  backToRegion,
  startPlanCheckout,
  simulateModalPayment,
  selectPlan,
} = usePlanCheckout(
  (m, v) => emit("toast", m, v),
  () => emit("planUpdated")
);
</script>

<template>
  <PayoutTab
    v-if="tab === 'payout'"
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
      @back="backToRegion"
      @selectMethod="startPlanCheckout"
      @simulate="simulateModalPayment"
    />
  </section>
</template>
