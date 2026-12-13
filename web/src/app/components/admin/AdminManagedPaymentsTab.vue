<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { apiJson, extractApiError, formatCurrency } from "../../lib/api";
import { downloadCsv } from "../../lib/csvExport";
import { useI18n } from "../../composables/useI18n";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
}>();

const { t } = useI18n();
const loading = ref(false);
const busyId = ref<string | null>(null);
const payments = ref<any[]>([]);
const modeFilter = ref("ALL");
const holdTarget = ref<any | null>(null);
const holdReason = ref("");

const filtered = computed(() => {
  if (modeFilter.value === "ALL") return payments.value;
  if (modeFilter.value === "HELD") return payments.value.filter((p) => p.held);
  return payments.value.filter((p) => p.mode === modeFilter.value);
});

async function load() {
  loading.value = true;
  try {
    const res = await apiJson<any>("/v1/admin/managed-payments");
    payments.value = res.payments || [];
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("admin.mpLoadError")), "error");
  } finally {
    loading.value = false;
  }
}

async function submitHold() {
  if (!holdTarget.value) return;
  busyId.value = holdTarget.value.paymentId;
  try {
    await apiJson(
      `/v1/admin/managed-payments/${encodeURIComponent(holdTarget.value.paymentId)}/hold`,
      {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ reason: holdReason.value.trim() || undefined }),
      }
    );
    holdTarget.value = null;
    holdReason.value = "";
    emit("toast", t("admin.mpHoldSuccess"), "success");
    await load();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("admin.mpActionError")), "error");
  } finally {
    busyId.value = null;
  }
}

async function releasePayment(paymentId: string) {
  busyId.value = paymentId;
  try {
    await apiJson(`/v1/admin/managed-payments/${encodeURIComponent(paymentId)}/release`, {
      method: "POST",
    });
    emit("toast", t("admin.mpReleaseSuccess"), "success");
    await load();
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("admin.mpActionError")), "error");
  } finally {
    busyId.value = null;
  }
}

function exportCsv() {
  downloadCsv(
    `tertaut-managed-payments-${new Date().toISOString().slice(0, 10)}.csv`,
    [
      "paymentId",
      "builderEmail",
      "orderId",
      "amount",
      "netAmount",
      "currency",
      "mode",
      "status",
      "held",
      "heldReason",
      "createdAt",
    ],
    filtered.value.map((p) => [
      p.paymentId,
      p.builderEmail || p.builderId,
      p.orderId || "",
      p.amount,
      p.netAmount,
      p.currency,
      p.mode,
      p.status,
      p.held,
      p.heldReason || "",
      p.createdAt,
    ])
  );
}

onMounted(load);
</script>

<template>
  <section class="bg-surface">
    <div
      class="flex flex-wrap items-center justify-between gap-3 border-b-2 border-slate-950 bg-slate-100 px-4 py-3 lg:px-6"
    >
      <div class="flex items-center gap-2">
        <span class="font-mono text-xs font-extrabold uppercase text-slate-950">
          {{ t("admin.tabManagedPayments") }} ({{ filtered.length }})
        </span>
        <select
          v-model="modeFilter"
          class="h-9 border-2 border-slate-950 bg-surface px-2.5 font-mono text-xs font-bold"
        >
          <option value="ALL">ALL</option>
          <option value="sandbox">SANDBOX</option>
          <option value="live">LIVE</option>
          <option value="HELD">HELD</option>
        </select>
      </div>
      <div class="flex items-center gap-2">
        <AppButton size="sm" variant="secondary" @click="exportCsv">Export CSV</AppButton>
        <AppButton size="sm" variant="secondary" :loading="loading" @click="load">{{
          t("managedPayment.refresh")
        }}</AppButton>
      </div>
    </div>

    <div
      v-if="holdTarget"
      class="flex flex-wrap items-center gap-2 border-b-2 border-slate-950 bg-amber-50 px-4 py-3 text-xs lg:px-6"
    >
      <span class="font-mono font-bold">{{ holdTarget.paymentId }}:</span>
      <input
        v-model="holdReason"
        type="text"
        :placeholder="t('admin.mpHoldReasonPlaceholder')"
        class="h-9 min-w-[220px] flex-1 border-2 border-slate-950 bg-surface px-3 text-xs"
      />
      <AppButton
        size="sm"
        variant="danger"
        :loading="busyId === holdTarget.paymentId"
        @click="submitHold"
      >
        {{ t("admin.mpConfirmHold") }}
      </AppButton>
      <AppButton size="sm" variant="secondary" @click="holdTarget = null">{{
        t("managedPayment.close")
      }}</AppButton>
    </div>

    <div v-if="!filtered.length" class="p-10 text-center text-xs font-semibold text-slate-600">
      {{ t("admin.mpEmpty") }}
    </div>
    <div v-else class="overflow-x-auto">
      <table class="w-full border-collapse text-left">
        <thead>
          <tr
            class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
          >
            <th class="px-4 lg:px-6">{{ t("admin.mpColPayment") }}</th>
            <th class="px-4 lg:px-6">{{ t("admin.mpColAmount") }}</th>
            <th class="px-4 lg:px-6">{{ t("admin.mpColStatus") }}</th>
            <th class="px-4 lg:px-6">{{ t("admin.mpColDate") }}</th>
            <th class="px-4 text-right lg:px-6">{{ t("admin.mpColAction") }}</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-slate-200 text-xs">
          <tr v-for="p in filtered" :key="p.paymentId" class="h-12 hover:bg-slate-50">
            <td class="px-4 py-2.5 lg:px-6">
              <div class="font-mono font-bold text-slate-950">{{ p.paymentId }}</div>
              <div class="font-mono text-[11px] text-slate-600">
                {{ p.builderEmail || p.builderId }}
              </div>
            </td>
            <td class="px-4 font-mono font-semibold lg:px-6">
              {{ formatCurrency(p.amount, p.currency) }}
            </td>
            <td class="px-4 lg:px-6">
              <div class="flex flex-wrap items-center gap-1.5">
                <AppBadge :tone="p.mode === 'sandbox' ? 'info' : 'neutral'">{{
                  p.mode.toUpperCase()
                }}</AppBadge>
                <AppBadge :tone="p.status === 'paid' ? 'success' : 'warning'">{{
                  p.status.toUpperCase()
                }}</AppBadge>
                <AppBadge v-if="p.held" tone="danger">HELD</AppBadge>
              </div>
              <p v-if="p.heldReason" class="mt-0.5 text-[11px] text-rose-700">{{ p.heldReason }}</p>
            </td>
            <td class="px-4 font-mono text-[11px] whitespace-nowrap text-slate-600 lg:px-6">
              {{
                p.createdAt
                  ? new Date(p.createdAt).toLocaleString("id-ID", {
                      dateStyle: "medium",
                      timeStyle: "short",
                    })
                  : "-"
              }}
            </td>
            <td class="px-4 text-right lg:px-6">
              <AppButton
                v-if="p.status === 'paid' && !p.held"
                size="sm"
                variant="danger"
                :disabled="busyId === p.paymentId"
                @click="holdTarget = p"
              >
                {{ t("admin.mpHoldBtn") }}
              </AppButton>
              <AppButton
                v-else-if="p.held"
                size="sm"
                variant="accent"
                :loading="busyId === p.paymentId"
                @click="releasePayment(p.paymentId)"
              >
                {{ t("admin.mpReleaseBtn") }}
              </AppButton>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>
