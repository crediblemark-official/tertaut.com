<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../lib/api";
import { downloadCsv } from "../../lib/csvExport";
import { useI18n } from "../../composables/useI18n";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import ProductSubTabBar from "./shell/ProductSubTabBar.vue";
import ManagedPaymentSettings from "./payments/ManagedPaymentSettings.vue";
import CreatePaymentLinkSheet from "./payments/CreatePaymentLinkSheet.vue";
import ManagedPaymentKpiRail from "./payments/ManagedPaymentKpiRail.vue";
import ManagedPaymentTable from "./payments/ManagedPaymentTable.vue";

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
}>();

const { t } = useI18n();
const setupOpen = ref(false);
const setupTab = ref<"api" | "webhooks" | "settings">("api");
const createOpen = ref(false);
const paymentSearch = ref("");
const loading = ref(false);
const account = ref<any | null>(null);
const deliveries = ref<any[]>([]);
const payments = ref<any[]>([]);
const balance = ref({ availableCents: 0, pendingCents: 0, heldCents: 0, payoutsCents: 0 });

const viewMode = computed<"live" | "test">(() =>
  account.value?.mode === "live" ? "live" : "test"
);

const filteredPayments = computed(() => {
  const q = paymentSearch.value.trim().toLowerCase();
  if (!q) return payments.value;
  return payments.value.filter(
    (p) =>
      String(p.paymentId || "")
        .toLowerCase()
        .includes(q) ||
      String(p.orderId || "")
        .toLowerCase()
        .includes(q) ||
      String(p.sourceAppId || "")
        .toLowerCase()
        .includes(q)
  );
});

const needsInitialSetup = computed(
  () => !loading.value && payments.value.length === 0 && !account.value?.webhookUrl
);

async function loadAll() {
  loading.value = true;
  try {
    const acctRes = await apiJson<any>("/v1/managed-payment/account");
    account.value = acctRes.account;
    deliveries.value = acctRes.deliveries || [];
    const mode = acctRes.account?.mode === "live" ? "live" : "sandbox";
    const payRes = await apiJson<any>(`/v1/payments?mode=${mode}`);
    payments.value = payRes.payments || [];
    if (payRes.balance) balance.value = payRes.balance;
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("managedPayment.loadError")), "error");
  } finally {
    loading.value = false;
  }
}

async function switchEnv(next: "live" | "sandbox") {
  try {
    await apiJson("/v1/managed-payment/account", {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ mode: next }),
    });
    await loadAll();
    emit(
      "toast",
      t("managedPayment.switchedMode", { mode: next === "live" ? "LIVE" : "TEST" }),
      "success"
    );
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("managedPayment.switchModeError")), "error");
  }
}

async function simulateOutcome(paymentId: string, outcome: "paid" | "failed") {
  try {
    await apiJson(`/v1/payments/${encodeURIComponent(paymentId)}/simulate`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ outcome }),
    });
    emit("toast", t("managedPayment.simSuccess", { outcome }), "success");
    await loadAll();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("managedPayment.simError")), "error");
  }
}

function toggleSetup() {
  setupTab.value = "api";
  setupOpen.value = !setupOpen.value;
}

async function copyLink(url: string) {
  await copyText(url);
  emit("toast", t("managedPayment.copied", { label: "Payment Link" }), "success");
}

function exportCsv() {
  downloadCsv(
    `tertaut-payments-${viewMode.value}-${new Date().toISOString().slice(0, 10)}.csv`,
    ["paymentId", "orderId", "amount", "netAmount", "currency", "status", "mode", "createdAt"],
    filteredPayments.value.map((p) => [
      p.paymentId,
      p.orderId || "",
      p.amount,
      p.netAmount,
      p.currency,
      p.status,
      p.mode,
      p.createdAt,
    ])
  );
}

onMounted(loadAll);
</script>

<template>
  <section class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <div class="bg-slate-100 lg:flex lg:items-stretch lg:justify-between">
      <div class="flex min-w-0 flex-1 items-stretch overflow-x-auto bg-slate-100">
        <div
          class="flex shrink-0 items-center gap-2.5 border-r border-slate-300 px-4 py-2 whitespace-nowrap lg:px-5"
        >
          <span class="font-mono text-xs font-extrabold text-slate-950">{{
            account?.id || "mpa_••••"
          }}</span>
          <AppBadge :tone="viewMode === 'test' ? 'info' : 'success'" class="shrink-0">
            {{ viewMode === "test" ? "TEST" : "LIVE" }}
          </AppBadge>
        </div>
        <ProductSubTabBar
          inline
          :tabs="[
            { id: 'live', label: 'LIVE', icon: 'zap' },
            { id: 'sandbox', label: 'TEST', icon: 'terminal' },
          ]"
          :activeId="viewMode === 'test' ? 'sandbox' : 'live'"
          @select="(id) => switchEnv(id as 'live' | 'sandbox')"
        />
      </div>

      <div class="flex flex-wrap items-stretch border-t-2 border-slate-950 lg:border-t-0">
        <button
          type="button"
          @click="toggleSetup"
          :aria-expanded="setupOpen"
          aria-controls="managed-payment-settings"
          class="flex min-h-[44px] flex-1 items-center justify-center gap-1.5 border-r border-slate-300 bg-surface px-4 font-mono text-xs font-bold text-slate-950 transition hover:bg-slate-50 lg:flex-none lg:border-l-2 lg:border-l-slate-950 lg:border-r-0"
        >
          <AppIcon name="sliders" :size="14" />
          <span>{{ t("managedPayment.apiSettings") }}</span>
        </button>
        <button
          v-if="viewMode === 'test'"
          type="button"
          @click="createOpen = true"
          class="flex min-h-[44px] flex-1 items-center justify-center gap-1.5 bg-amber-300 px-5 font-mono text-xs font-extrabold text-slate-950 transition hover:bg-amber-400 lg:flex-none lg:border-l-2 lg:border-slate-950"
        >
          <AppIcon name="plus" :size="14" />
          <span>{{ t("managedPayment.createLink") }}</span>
        </button>
      </div>
    </div>

    <div
      v-if="viewMode === 'live'"
      class="flex flex-wrap items-center justify-between gap-2 bg-amber-50 px-4 py-2.5 text-xs text-slate-900 lg:px-6"
    >
      <span>{{ t("managedPayment.liveNotReady") }}</span>
      <AppButton size="sm" variant="accent" @click="switchEnv('sandbox')">
        {{ t("managedPayment.switchToTest") }}
      </AppButton>
    </div>

    <div
      v-else-if="needsInitialSetup"
      class="flex flex-wrap items-center justify-between gap-2 bg-amber-50 px-4 py-2.5 text-xs text-slate-900 lg:px-6"
    >
      <span
        ><strong>{{ t("managedPayment.initialTitle") }}</strong>
        {{ t("managedPayment.initialBody") }}</span
      >
      <button
        type="button"
        @click="
          setupTab = 'api';
          setupOpen = true;
        "
        class="font-mono text-xs font-extrabold text-slate-950 underline decoration-amber-500 decoration-2 underline-offset-4"
      >
        {{ t("managedPayment.openSettings") }}
      </button>
    </div>

    <ManagedPaymentKpiRail :balance="balance" :viewMode="viewMode" />

    <ManagedPaymentTable
      v-if="!setupOpen"
      :payments="filteredPayments"
      :totalCount="payments.length"
      :loading="loading"
      :viewMode="viewMode"
      v-model:search="paymentSearch"
      @refresh="loadAll"
      @exportCsv="exportCsv"
      @copyLink="copyLink"
      @simulate="simulateOutcome"
    />

    <ManagedPaymentSettings
      v-else
      :account="account"
      :deliveries="deliveries"
      :viewMode="viewMode"
      :initialTab="setupTab"
      @close="setupOpen = false"
      @refresh="loadAll"
      @toast="(msg, variant) => emit('toast', msg, variant)"
    />

    <CreatePaymentLinkSheet
      :open="createOpen"
      :viewMode="viewMode"
      @close="createOpen = false"
      @created="loadAll"
      @toast="(msg, variant) => emit('toast', msg, variant)"
    />
  </section>
</template>
