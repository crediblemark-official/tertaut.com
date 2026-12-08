<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import { apiJson, extractApiError, formatCurrency } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

const { t } = useI18n();
const showModal = ref(false);

const props = defineProps<{
  connectors: any[];
  ledgerEntries?: any[];
  payoutSummary?: any;
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  planUpdated: [];
}>();

const payoutDestType = ref("bank_local");
const bankCode = ref("BCA");
const accountNumber = ref("");
const accountHolder = ref("");
const payoutDestLabel = ref("");
const payoutAmount = ref(100000);
const requestingPayout = ref(false);

async function submitPayout() {
  const avail = Number(props.payoutSummary?.availableCents ?? 0);
  const label =
    payoutDestType.value === "bank_local"
      ? `${bankCode.value.trim().toUpperCase()} · ${accountNumber.value.trim()} · ${accountHolder.value.trim()}`
      : payoutDestLabel.value.trim();
  const validBank =
    payoutDestType.value !== "bank_local" ||
    (bankCode.value.trim() && accountNumber.value.trim() && accountHolder.value.trim());
  if (!validBank || !label || payoutAmount.value <= 0) {
    emit("toast", t("payout.invalidForm"), "error");
    return;
  }
  if (payoutAmount.value > avail) {
    emit("toast", t("payout.exceedsBalance"), "error");
    return;
  }
  requestingPayout.value = true;
  try {
    await apiJson("/v1/account/payouts", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        destinationType: payoutDestType.value,
        destinationLabel: label,
        amountCents: payoutAmount.value,
      }),
    });
    accountNumber.value = "";
    accountHolder.value = "";
    payoutDestLabel.value = "";
    showModal.value = false;
    emit("toast", t("payout.submittedToast"));
    emit("planUpdated");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("common.errorGeneric")), "error");
  } finally {
    requestingPayout.value = false;
  }
}
</script>

<template>
  <section class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <!-- 3-Card Neo-Brutalist KPI Grid -->
    <div class="grid grid-cols-1 gap-4 p-4 sm:grid-cols-3 lg:p-6">
      <div class="border-2 border-slate-950 bg-amber-300 p-4 wa-cta-offset">
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-950">
          {{ t("payout.availableSaldo") }}
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ formatCurrency(props.payoutSummary?.availableCents ?? 0, "IDR") }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] font-bold text-slate-900">
          {{ t("payout.readySub") }}
        </div>
      </div>
      <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          {{ t("payout.heldSaldo") }} (24h)
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ formatCurrency(props.payoutSummary?.pendingSettlementCents ?? 0, "IDR") }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] text-slate-600">{{ t("payout.clearingSub") }}</div>
      </div>
      <div class="border-2 border-slate-950 bg-surface p-4 wa-cta-offset">
        <div class="font-mono text-[11px] font-extrabold uppercase tracking-wider text-slate-700">
          {{ t("gateways.title") }}
        </div>
        <div class="mt-2 font-mono text-2xl font-extrabold tabular-nums text-slate-950 sm:text-3xl">
          {{ connectors.length }}
        </div>
        <div class="mt-1.5 font-mono text-[11px] text-slate-600">{{ t("payout.gatewaySub") }}</div>
      </div>
    </div>

    <!-- Full-Width Toolbar + Tables -->
    <div class="bg-surface">
      <div
        class="flex flex-wrap items-center justify-between gap-3 border-b border-slate-950 bg-slate-50 px-4 py-2.5 lg:px-6"
      >
        <span class="font-mono text-xs font-extrabold uppercase text-slate-950">
          {{ t("payout.ledgerTitle") }} ({{ (ledgerEntries || []).length }})
        </span>
        <AppButton size="sm" variant="accent" @click="showModal = true"
          >+ {{ t("payout.requestBtn") }}</AppButton
        >
      </div>

      <div
        v-if="(props.payoutSummary?.payouts || []).length > 0"
        class="border-b-2 border-slate-950"
      >
        <div
          class="bg-slate-50 px-4 py-2 font-mono text-[11px] font-bold uppercase text-slate-700 lg:px-6"
        >
          {{ t("payout.historyTitle") }} ({{ props.payoutSummary.payouts.length }})
        </div>
        <div class="overflow-x-auto">
          <table class="w-full border-collapse text-left">
            <thead>
              <tr
                class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
              >
                <th class="px-4 lg:px-6">Jalur</th>
                <th class="px-4 lg:px-6">Tujuan</th>
                <th class="px-4 lg:px-6">Nominal</th>
                <th class="px-4 text-right lg:px-6">Status</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-200 text-xs">
              <tr
                v-for="p in props.payoutSummary.payouts"
                :key="p.id"
                class="h-12 hover:bg-slate-50"
              >
                <td class="px-4 font-mono uppercase lg:px-6">{{ p.destinationType }}</td>
                <td class="px-4 lg:px-6">{{ p.destinationLabel }}</td>
                <td class="px-4 font-mono font-semibold lg:px-6">
                  {{ formatCurrency(p.amountCents, p.currency) }}
                </td>
                <td class="px-4 text-right font-mono font-bold text-amber-700 lg:px-6">
                  {{ p.status }}
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <div class="overflow-x-auto">
        <table class="w-full border-collapse text-left">
          <thead>
            <tr
              class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
            >
              <th class="px-4 lg:px-6">Provider</th>
              <th class="px-4 lg:px-6">Produk</th>
              <th class="px-4 lg:px-6">Email</th>
              <th class="px-4 text-right lg:px-6">Net</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200 text-xs">
            <tr v-if="!ledgerEntries || ledgerEntries.length === 0">
              <td colspan="4" class="py-10 text-center text-slate-600">
                Belum ada entri settlement dari webhook pembayaran.
              </td>
            </tr>
            <tr v-for="e in ledgerEntries" :key="e.id" class="h-12 hover:bg-slate-50">
              <td class="px-4 font-mono font-bold uppercase text-slate-950 lg:px-6">
                {{ e.provider }}
              </td>
              <td class="px-4 text-slate-700 lg:px-6">{{ e.productName || e.appId }}</td>
              <td class="px-4 text-slate-600 lg:px-6">{{ e.customerEmail || "—" }}</td>
              <td
                class="px-4 text-right font-mono font-semibold tabular-nums lg:px-6"
                :class="e.netAmountCents < 0 ? 'text-rose-700' : 'text-emerald-700'"
              >
                {{ formatCurrency(e.netAmountCents, e.currency) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <BottomSheet
      :open="showModal"
      :title="t('payout.requestBtn')"
      maxWidth="lg"
      @close="showModal = false"
    >
      <form @submit.prevent="submitPayout" class="space-y-4 p-5 text-sm">
        <p class="text-xs text-slate-600">{{ t("payout.formDesc") }}</p>
        <div class="space-y-1.5">
          <label
            for="payout-type"
            class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
            >{{ t("payout.channelLabel") }}</label
          >
          <select
            id="payout-type"
            v-model="payoutDestType"
            class="h-[44px] w-full rounded-none border-2 border-slate-950 bg-surface px-3 text-xs font-medium text-slate-950"
          >
            <option value="bank_local">{{ t("payout.bankLocalOpt") }}</option>
            <option value="usdc">{{ t("payout.usdcOpt") }}</option>
          </select>
        </div>
        <template v-if="payoutDestType === 'bank_local'">
          <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <AppInput
              id="payout-bank"
              v-model="bankCode"
              :label="t('admin.bankCodeLabel')"
              placeholder="BCA / MANDIRI / BRI"
              required
              mono
            />
            <AppInput
              id="payout-acct"
              v-model="accountNumber"
              :label="t('admin.accountNumberLabel')"
              placeholder="1234567890"
              required
              mono
            />
          </div>
          <AppInput
            id="payout-holder"
            v-model="accountHolder"
            :label="t('admin.accountHolderLabel')"
            placeholder="Nama Pemilik Rekening"
            required
          />
        </template>
        <AppInput
          v-else
          id="payout-dest"
          v-model="payoutDestLabel"
          :label="t('payout.walletLabel')"
          placeholder="0x..."
          required
          mono
        />
        <AppInput
          id="payout-amount"
          v-model="payoutAmount"
          type="number"
          :label="`${t('payout.amount')} (${payoutDestType === 'usdc' ? 'USDC cents' : 'IDR'})`"
          mono
        />
        <div class="flex justify-end gap-2 pt-2">
          <AppButton variant="secondary" @click="showModal = false">{{
            t("common.cancel")
          }}</AppButton>
          <AppButton type="submit" variant="accent" :loading="requestingPayout">{{
            t("payout.requestBtn")
          }}</AppButton>
        </div>
      </form>
    </BottomSheet>
  </section>
</template>
