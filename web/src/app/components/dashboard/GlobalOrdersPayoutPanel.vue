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

  <section v-else-if="tab === 'gateways'" class="space-y-6 bg-slate-100/60 p-4 lg:p-6">
    <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
      <h2 class="text-base font-extrabold tracking-tight text-slate-950">
        Payment Gateways &amp; MoR Connectors
      </h2>
      <p class="mt-0.5 text-xs text-slate-600">
        Ringkasan konektor pembayaran (Midtrans, Xendit, Mayar, Stripe, Paddle, Polar, Creem) yang
        terhubung ke akun Anda.
      </p>
    </div>

    <div
      v-if="connectors.length === 0"
      class="border-2 border-dashed border-slate-950 bg-surface p-6 text-xs text-slate-700"
    >
      Belum ada Payment Gateway yang dikonfigurasi. Buka salah satu produk lalu masuk ke tab
      <strong>Monetization &amp; Billing → Payment Webhook</strong> untuk menghubungkan gateway.
    </div>

    <div v-else class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
      <div
        v-for="c in connectors"
        :key="c.id || c.provider"
        class="flex flex-col justify-between border-2 border-slate-950 bg-surface p-4 text-xs wa-cta-offset"
      >
        <div class="flex items-start justify-between gap-2">
          <div>
            <p class="font-mono text-sm font-extrabold uppercase text-slate-950">
              {{ c.provider }}
            </p>
            <p class="mt-1 font-mono text-[11px] text-slate-600">
              Track: {{ c.track || "BYO / Dual-Track" }}
            </p>
          </div>
          <span
            :class="c.enabled ? 'bg-emerald-300 text-slate-950' : 'bg-slate-200 text-slate-700'"
            class="border border-slate-950 px-2 py-0.5 font-mono text-[10px] font-extrabold uppercase"
          >
            {{ c.enabled ? "AKTIF" : "NONAKTIF" }}
          </span>
        </div>
        <button
          v-if="products && products.length > 0"
          type="button"
          @click="emit('openProduct', products[0].id)"
          class="mt-4 inline-flex min-h-[36px] items-center justify-center border-2 border-slate-950 bg-amber-400 px-3 font-bold text-slate-950 wa-btn-neo transition hover:bg-amber-300"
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
