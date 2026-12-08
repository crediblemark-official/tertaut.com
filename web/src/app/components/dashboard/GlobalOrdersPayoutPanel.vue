<script setup lang="ts">
import { computed } from "vue";
import { usePlanCheckout } from "../../composables/usePlanCheckout";
import AccountBillingTab from "./orders/AccountBillingTab.vue";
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

  <section v-else-if="tab === 'gateways'" class="space-y-6 p-4 lg:p-6">
    <div>
      <h2 class="text-sm font-bold text-slate-950">Payment Gateways & MoR Connectors</h2>
      <p class="mt-0.5 text-xs text-slate-500">
        Ringkasan konektor pembayaran (Midtrans, Xendit, Mayar, Stripe, Paddle, Polar, Creem) yang
        terhubung ke akun Anda.
      </p>
    </div>

    <div
      v-if="connectors.length === 0"
      class="rounded-lg border border-slate-200 bg-slate-50 p-5 text-xs text-slate-600"
    >
      Belum ada Payment Gateway yang dikonfigurasi. Buka salah satu produk lalu masuk ke tab
      <strong>Monetization & Billing → Payment Webhook</strong> untuk menghubungkan gateway.
    </div>

    <div v-else class="divide-y divide-slate-200 rounded-lg border border-slate-200 bg-white">
      <div
        v-for="c in connectors"
        :key="c.id || c.provider"
        class="flex flex-wrap items-center justify-between gap-3 px-4 py-3 text-xs"
      >
        <div>
          <p class="font-bold uppercase text-slate-950">{{ c.provider }}</p>
          <p class="mt-0.5 text-slate-500">
            Status: {{ c.enabled ? "Aktif" : "Nonaktif" }} · Track:
            {{ c.track || "BYO / Dual-Track" }}
          </p>
        </div>
        <button
          v-if="products && products.length > 0"
          type="button"
          @click="emit('openProduct', products[0].id)"
          class="font-semibold text-amber-700 hover:underline"
        >
          Kelola di Workspace →
        </button>
      </div>
    </div>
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
