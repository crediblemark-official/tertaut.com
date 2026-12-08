<script setup lang="ts">
import { computed } from "vue";
import { usePlanCheckout } from "../../composables/usePlanCheckout";
import AccountBillingTab from "./orders/AccountBillingTab.vue";
import BillingPanel from "./BillingPanel.vue";
import OrdersTab from "./orders/OrdersTab.vue";
import PayoutTab from "./orders/PayoutTab.vue";
import PlanCheckoutModal from "./PlanCheckoutModal.vue";

const props = defineProps<{
  tab: "customers" | "payout" | "gateways" | "account";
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
    v-if="tab === 'customers'"
    :licenses="licenses"
    :productNameById="productNameById"
    @toast="(m, v) => emit('toast', m, v)"
    @openProduct="(id) => emit('openProduct', id)"
  />

  <section v-else-if="tab === 'gateways'" class="bg-slate-100/60">
    <div class="border-b-2 border-slate-950 bg-surface px-4 py-3 lg:px-6">
      <h2 class="text-base font-extrabold tracking-tight text-slate-950">
        Payment Gateways &amp; MoR Connectors
      </h2>
      <p class="mt-0.5 text-xs text-slate-600">
        Konfigurasi global konektor pembayaran (Midtrans, Xendit, Mayar, Stripe, Paddle, Polar,
        Creem) — berlaku untuk semua produk di akun Anda.
      </p>
    </div>
    <BillingPanel
      :appId="products?.[0]?.id || '<TERTAUT_APP_ID>'"
      :connectors="connectors"
      @refresh="emit('planUpdated')"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </section>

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
