<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { apiJson, extractApiError, formatCurrency } from "../lib/api";
import { useI18n } from "../composables/useI18n";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";
import AppInput from "./common/AppInput.vue";

const { t } = useI18n();
const paymentId = ref("");
const payment = ref<any | null>(null);
const loading = ref(true);
const loadError = ref("");
const email = ref("");
const method = ref<"qris" | "va" | "card">("qris");
const busy = ref(false);
const error = ref("");
const completed = ref(false);

const formattedAmount = computed(() =>
  payment.value ? formatCurrency(payment.value.amount, payment.value.currency || "IDR") : ""
);

function safeHttpUrl(raw?: string | null): string | null {
  if (!raw) return null;
  try {
    const parsed = new URL(raw, window.location.origin);
    return parsed.protocol === "http:" || parsed.protocol === "https:" ? parsed.toString() : null;
  } catch {
    return null;
  }
}

const safeCancelUrl = computed(() => safeHttpUrl(payment.value?.cancelReturnUrl));
const safeSuccessUrl = computed(() => safeHttpUrl(payment.value?.successReturnUrl));

onMounted(async () => {
  const params = new URLSearchParams(window.location.search);
  const id = (params.get("id") || "").trim();
  paymentId.value = id;
  if (!id) {
    loading.value = false;
    loadError.value = t("payLink.missingId");
    return;
  }
  try {
    const data = await apiJson<any>(`/v1/managed-payment/public/${encodeURIComponent(id)}`);
    payment.value = data;
    if (data.currency === "USD") method.value = "card";
    if (data.status === "paid") completed.value = true;
  } catch (e: any) {
    loadError.value = extractApiError(e?.message, t("payLink.notFound"));
  } finally {
    loading.value = false;
  }
});

async function submitPayment() {
  if (!paymentId.value) return;
  busy.value = true;
  error.value = "";
  try {
    const res = await apiJson<any>(
      `/v1/managed-payment/public/${encodeURIComponent(paymentId.value)}/complete`,
      {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          paymentMethod: method.value,
          customerEmail: email.value.trim() || undefined,
        }),
      }
    );
    const safeRedirect = safeHttpUrl(res.redirectUrl);
    if (safeRedirect) {
      window.location.href = safeRedirect;
      return;
    }
    completed.value = true;
  } catch (e: any) {
    error.value = extractApiError(e?.message, t("payLink.processError"));
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <div class="mx-auto max-w-lg sm:px-4 sm:py-10">
    <div class="border-b-2 border-slate-950 bg-surface sm:border-2 sm:wa-dialog-offset">
      <div class="p-5 sm:p-6">
        <div class="border-b-2 border-slate-950 pb-4">
          <div class="flex items-center justify-between gap-3">
            <span class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-700">
              {{ payment?.merchantName || "Tertaut Managed Payment" }}
            </span>
            <AppBadge v-if="payment?.mode === 'sandbox'" tone="info">TEST</AppBadge>
          </div>
          <h1 class="mt-2 text-lg font-extrabold tracking-tight text-slate-950">
            {{
              payment?.description ||
              (payment?.orderId
                ? t("payLink.paymentFor", { id: payment.orderId })
                : t("payLink.defaultCheckout"))
            }}
          </h1>
          <p v-if="payment" class="mt-0.5 font-mono text-xs text-slate-600">
            {{ formattedAmount }}
            <span v-if="payment.orderId"> · {{ payment.orderId }}</span>
          </p>
        </div>

        <div v-if="loading" class="py-10 text-center text-xs text-slate-600">
          {{ t("payLink.loading") }}
        </div>

        <div
          v-else-if="loadError"
          class="mt-6 border-2 border-slate-950 bg-rose-50 p-4 text-xs text-rose-800"
        >
          <p class="font-semibold">{{ t("payLink.unavailableTitle") }}</p>
          <p class="mt-1">{{ loadError }}</p>
        </div>

        <div
          v-else-if="payment?.status === 'expired' || payment?.status === 'failed'"
          class="mt-6 border-2 border-slate-950 bg-rose-50 p-4 text-xs text-rose-800"
        >
          <p class="font-semibold uppercase">
            {{ t("payLink.statusTitle", { status: payment.status }) }}
          </p>
          <p class="mt-1">{{ t("payLink.expiredBody") }}</p>
          <a
            v-if="safeCancelUrl"
            :href="safeCancelUrl"
            rel="noopener noreferrer"
            class="mt-3 inline-flex border-2 border-slate-950 bg-surface px-3 py-1.5 font-mono text-xs font-bold text-slate-950"
          >
            {{ t("payLink.back") }}
          </a>
        </div>

        <div
          v-else-if="completed"
          class="mt-6 space-y-3 border-2 border-slate-950 bg-emerald-50 p-5 text-xs"
        >
          <p class="font-mono text-[11px] font-bold uppercase tracking-wider text-emerald-800">
            {{ t("payLink.paidTitle") }}
          </p>
          <p class="text-sm font-extrabold text-slate-950">
            {{ t("payLink.paidBody", { amount: formattedAmount }) }}
          </p>
          <p v-if="payment?.orderId" class="font-mono text-slate-700">
            Order ID: {{ payment.orderId }}
          </p>
          <a
            v-if="safeSuccessUrl"
            :href="safeSuccessUrl"
            rel="noopener noreferrer"
            class="inline-flex border-2 border-slate-950 bg-slate-950 px-3 py-2 font-mono text-xs font-bold text-white"
          >
            {{ t("payLink.backToApp") }}
          </a>
        </div>

        <form v-else @submit.prevent="submitPayment" class="mt-5 space-y-4 text-sm">
          <div
            v-if="payment?.mode === 'sandbox'"
            class="border-2 border-slate-950 bg-amber-300 px-3 py-2 text-xs font-semibold text-slate-950"
          >
            {{ t("payLink.sandboxBanner") }}
          </div>
          <AppInput
            id="mp-email"
            v-model="email"
            type="email"
            :label="t('payLink.receiptEmail')"
            placeholder="nama@perusahaan.com"
          />
          <div>
            <span class="mb-1.5 block font-semibold text-slate-700">{{
              t("payLink.methodLabel")
            }}</span>
            <div class="grid grid-cols-3 gap-2">
              <AppButton
                v-for="m in [
                  { id: 'qris', label: 'QRIS' },
                  { id: 'va', label: 'VA Bank' },
                  { id: 'card', label: 'Card' },
                ] as const"
                :key="m.id"
                :variant="method === m.id ? 'accent' : 'secondary'"
                size="sm"
                @click="method = m.id"
              >
                {{ m.label }}
              </AppButton>
            </div>
          </div>
          <div
            class="flex justify-between border-t-2 border-slate-950 pt-3 font-mono text-sm font-bold text-slate-950"
          >
            <span>{{ t("payLink.total") }}</span>
            <span>{{ formattedAmount }}</span>
          </div>
          <div
            v-if="error"
            role="alert"
            class="rounded-none border-2 border-slate-950 bg-rose-50 p-3 text-rose-700"
          >
            {{ error }}
          </div>
          <AppButton type="submit" block :loading="busy">
            {{
              payment?.mode === "sandbox"
                ? t("payLink.simPay", { amount: formattedAmount })
                : t("payLink.pay", { amount: formattedAmount })
            }}
          </AppButton>
        </form>

        <div class="mt-5 border-t-2 border-slate-950 pt-3 text-[11px] text-slate-600">
          {{ t("payLink.poweredBy") }}
        </div>
      </div>
    </div>
  </div>
</template>
