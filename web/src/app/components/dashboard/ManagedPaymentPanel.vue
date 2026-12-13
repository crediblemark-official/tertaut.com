<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../../lib/api";
import { downloadCsv } from "../../lib/csvExport";
import { useI18n } from "../../composables/useI18n";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import ProductSubTabBar from "./shell/ProductSubTabBar.vue";
import ManagedPaymentSettings from "./payments/ManagedPaymentSettings.vue";
import CreatePaymentLinkSheet from "./payments/CreatePaymentLinkSheet.vue";
import ManagedPaymentKpiRail from "./payments/ManagedPaymentKpiRail.vue";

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

async function copyValue(val: string, label: string) {
  await copyText(val);
  emit("toast", t("managedPayment.copied", { label }), "success");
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
    <!-- Top Unified Strip -->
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

    <!-- LIVE mode guard banner -->
    <div
      v-if="viewMode === 'live'"
      class="flex flex-wrap items-center justify-between gap-2 bg-amber-50 px-4 py-2.5 text-xs text-slate-900 lg:px-6"
    >
      <span>{{ t("managedPayment.liveNotReady") }}</span>
      <AppButton size="sm" variant="accent" @click="switchEnv('sandbox')">{{
        t("managedPayment.switchToTest")
      }}</AppButton>
    </div>

    <!-- One-time Setup Prompt -->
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

    <!-- 4-Card KPI Snap Rail -->
    <ManagedPaymentKpiRail :balance="balance" :viewMode="viewMode" />

    <!-- Daily Payments Table -->
    <div v-if="!setupOpen" class="bg-surface">
      <div
        class="border-b-2 border-slate-950 bg-slate-100 lg:flex lg:items-stretch lg:justify-between"
      >
        <div class="flex min-w-0 flex-1 items-center justify-between gap-2 px-4 py-2 lg:px-6">
          <span class="truncate font-mono text-xs font-extrabold uppercase text-slate-950">
            {{ t("managedPayment.paymentsCount", { count: filteredPayments.length }) }}
          </span>
          <div class="flex items-center gap-2">
            <AppButton
              v-if="filteredPayments.length"
              size="sm"
              variant="secondary"
              @click="exportCsv"
              >CSV</AppButton
            >
            <AppButton size="sm" variant="secondary" :loading="loading" @click="loadAll">{{
              t("managedPayment.refresh")
            }}</AppButton>
          </div>
        </div>
        <div
          class="flex items-center gap-2 border-t-2 border-slate-950 px-4 lg:w-72 lg:border-l-2 lg:border-t-0 lg:px-5"
        >
          <AppIcon name="search" :size="14" class="shrink-0 text-slate-500" />
          <input
            v-model="paymentSearch"
            type="search"
            :aria-label="t('managedPayment.searchLabel')"
            :placeholder="t('managedPayment.searchPlaceholder')"
            class="min-h-[44px] w-full bg-transparent text-xs text-slate-950 placeholder:text-slate-500 focus:outline-none"
          />
        </div>
      </div>

      <div
        v-if="loading && !payments.length"
        class="divide-y divide-slate-200 p-4 lg:px-6"
        aria-busy="true"
      >
        <div v-for="n in 3" :key="n" class="flex h-12 items-center justify-between gap-4 py-2">
          <div class="h-4 w-40 animate-pulse bg-slate-200"></div>
          <div class="h-4 w-24 animate-pulse bg-slate-200"></div>
        </div>
      </div>
      <div
        v-else-if="!filteredPayments.length"
        class="p-10 text-center text-xs font-semibold text-slate-600"
      >
        {{ t("managedPayment.emptyState", { mode: viewMode === "test" ? "TEST" : "LIVE" }) }}
      </div>
      <div v-else class="overflow-x-auto">
        <table class="w-full border-collapse text-left">
          <thead>
            <tr
              class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
            >
              <th class="px-4 lg:px-6">{{ t("managedPayment.colId") }}</th>
              <th class="px-4 lg:px-6">{{ t("managedPayment.colAmount") }}</th>
              <th class="px-4 lg:px-6">{{ t("managedPayment.colNet") }}</th>
              <th class="px-4 lg:px-6">{{ t("managedPayment.colStatus") }}</th>
              <th class="px-4 text-right lg:px-6">{{ t("managedPayment.colAction") }}</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200 text-xs">
            <tr v-for="p in filteredPayments" :key="p.paymentId" class="h-12 hover:bg-slate-50">
              <td class="px-4 py-2.5 lg:px-6">
                <div class="font-mono font-bold text-slate-950">{{ p.paymentId }}</div>
                <div class="font-mono text-[11px] text-slate-600">
                  {{ p.orderId || "-" }}
                  <span
                    v-if="p.sourceAppId"
                    class="ml-1 border border-slate-950 bg-amber-100 px-1 py-0.5 text-[10px] font-bold text-slate-950"
                  >
                    {{ p.sourceAppId }}
                  </span>
                </div>
              </td>
              <td class="px-4 font-mono font-semibold lg:px-6">
                {{ formatCurrency(p.amount, p.currency) }}
              </td>
              <td class="px-4 font-mono text-slate-700 lg:px-6">
                {{ formatCurrency(p.netAmount, p.currency) }}
              </td>
              <td class="px-4 lg:px-6">
                <AppBadge
                  :tone="
                    p.status === 'paid'
                      ? 'success'
                      : p.status === 'failed' || p.status === 'expired'
                        ? 'danger'
                        : 'info'
                  "
                >
                  {{ p.status.toUpperCase() }}
                </AppBadge>
              </td>
              <td class="px-4 text-right lg:px-6">
                <div class="inline-flex flex-wrap justify-end gap-1.5">
                  <AppButton
                    size="sm"
                    variant="secondary"
                    @click="copyValue(p.paymentLinkUrl, 'Payment Link')"
                    >{{ t("managedPayment.copyLink") }}</AppButton
                  >
                  <template v-if="p.status === 'pending' && p.mode === 'sandbox'">
                    <AppButton
                      size="sm"
                      variant="accent"
                      @click="simulateOutcome(p.paymentId, 'paid')"
                      >{{ t("managedPayment.simPaid") }}</AppButton
                    >
                    <AppButton
                      size="sm"
                      variant="secondary"
                      @click="simulateOutcome(p.paymentId, 'failed')"
                      >{{ t("managedPayment.simFail") }}</AppButton
                    >
                  </template>
                </div>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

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
