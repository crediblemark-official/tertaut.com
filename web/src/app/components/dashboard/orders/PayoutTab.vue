<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError, formatCurrency } from "../../../lib/api";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";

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
const payoutDestLabel = ref("");
const payoutAmount = ref(100000);
const requestingPayout = ref(false);

async function submitPayout() {
  const avail = Number(props.payoutSummary?.availableCents ?? 0);
  if (!payoutDestLabel.value.trim() || payoutAmount.value <= 0) {
    emit("toast", "Nominal dan tujuan payout wajib diisi", "error");
    return;
  }
  if (payoutAmount.value > avail) {
    emit(
      "toast",
      `Nominal melebihi saldo siap cair (${formatCurrency(avail, payoutDestType.value === "usdc" ? "USDC" : "IDR")})`,
      "error"
    );
    return;
  }
  requestingPayout.value = true;
  try {
    await apiJson("/v1/account/payouts", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        destinationType: payoutDestType.value,
        destinationLabel: payoutDestLabel.value.trim(),
        amountCents: payoutAmount.value,
      }),
    });
    payoutDestLabel.value = "";
    emit("toast", "Permintaan payout dikirim (PENDING)");
    emit("planUpdated");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal mengajukan payout"), "error");
  } finally {
    requestingPayout.value = false;
  }
}
</script>

<template>
  <section class="divide-y divide-slate-200 bg-surface">
    <!-- KPI Rail -->
    <div
      class="flex snap-x snap-mandatory overflow-x-auto divide-x divide-slate-200 sm:grid sm:grid-cols-3 sm:overflow-visible"
    >
      <div class="min-w-[65%] shrink-0 snap-start p-4 sm:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          Saldo Siap Cair
        </div>
        <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-emerald-700">
          {{ formatCurrency(props.payoutSummary?.availableCents ?? 0, "IDR") }}
        </div>
        <div class="mt-1 text-xs text-slate-600">Siap ditarik ke bank / wallet</div>
      </div>
      <div class="min-w-[65%] shrink-0 snap-start p-4 sm:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          Pending Settlement (24j)
        </div>
        <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ formatCurrency(props.payoutSummary?.pendingSettlementCents ?? 0, "IDR") }}
        </div>
        <div class="mt-1 text-xs text-slate-600">Menunggu kliring gateway</div>
      </div>
      <div class="min-w-[65%] shrink-0 snap-start p-4 sm:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          Konektor Pembayaran
        </div>
        <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ connectors.length }}
        </div>
        <div class="mt-1 text-xs text-slate-600">Gateway lokal &amp; global</div>
      </div>
    </div>

    <!-- 2-Column Hairline Split -->
    <div class="grid divide-y divide-slate-200 lg:grid-cols-12 lg:divide-x lg:divide-y-0">
      <div class="divide-y divide-slate-200 lg:col-span-5">
        <form @submit.prevent="submitPayout" class="space-y-4 p-4 lg:p-6">
          <div>
            <h2 class="text-sm font-bold text-slate-950">Ajukan Penarikan (Payout)</h2>
            <p class="mt-0.5 text-xs text-slate-600">
              Cairkan saldo bersih ke rekening bank lokal atau wallet USDC.
            </p>
          </div>
          <div class="space-y-1.5">
            <label for="payout-type" class="block text-xs font-semibold text-slate-700">
              Jalur Pencairan
            </label>
            <select
              id="payout-type"
              v-model="payoutDestType"
              class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 text-sm text-slate-950 focus:border-amber-600 focus:outline-none"
            >
              <option value="bank_local">Bank Lokal (IDR)</option>
              <option value="usdc">USDC Wallet</option>
            </select>
          </div>
          <AppInput
            id="payout-dest"
            v-model="payoutDestLabel"
            label="Nomor Rekening / Wallet"
            placeholder="BCA 1234567890 / 0x..."
            required
          />
          <AppInput
            id="payout-amount"
            v-model="payoutAmount"
            type="number"
            :label="`Nominal (${payoutDestType === 'usdc' ? 'USDC cents' : 'IDR'})`"
            mono
          />
          <AppButton type="submit" block :loading="requestingPayout">Ajukan</AppButton>
        </form>

        <div class="p-4 lg:p-6">
          <h2 class="mb-3 text-sm font-bold text-slate-950">
            Konektor Terhubung ({{ connectors.length }})
          </h2>
          <p v-if="connectors.length === 0" class="text-xs text-slate-600">
            Belum ada konektor. Buka workspace produk &rarr; Distribusi &amp; Webhook.
          </p>
          <ul v-else class="divide-y divide-slate-200 border-y border-slate-200">
            <li
              v-for="c in connectors"
              :key="c.id"
              class="flex items-center justify-between py-3 text-xs"
            >
              <div>
                <div class="font-bold uppercase text-slate-950">{{ c.provider }}</div>
                <div class="font-mono text-[11px] text-slate-600">Track: {{ c.track }}</div>
              </div>
              <AppBadge :tone="c.enabled ? 'success' : 'neutral'">
                {{ c.enabled ? "TERHUBUNG" : "NONAKTIF" }}
              </AppBadge>
            </li>
          </ul>
        </div>
      </div>

      <div class="divide-y divide-slate-200 lg:col-span-7">
        <div v-if="(props.payoutSummary?.payouts || []).length > 0" class="p-4 lg:p-6">
          <h2 class="mb-3 text-sm font-bold text-slate-950">
            Riwayat Pencairan ({{ props.payoutSummary.payouts.length }})
          </h2>
          <div class="overflow-x-auto border-y border-slate-200">
            <table class="w-full border-collapse text-left text-xs">
              <thead>
                <tr
                  class="border-b border-slate-200 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
                >
                  <th class="px-3 py-2.5">Jalur</th>
                  <th class="px-3 py-2.5">Tujuan</th>
                  <th class="px-3 py-2.5">Nominal</th>
                  <th class="px-3 py-2.5 text-right">Status</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-200">
                <tr v-for="p in props.payoutSummary.payouts" :key="p.id">
                  <td class="px-3 py-2.5 font-mono uppercase">{{ p.destinationType }}</td>
                  <td class="px-3 py-2.5">{{ p.destinationLabel }}</td>
                  <td class="px-3 py-2.5 font-mono font-semibold">
                    {{ formatCurrency(p.amountCents, p.currency) }}
                  </td>
                  <td class="px-3 py-2.5 text-right font-mono font-bold text-amber-700">
                    {{ p.status }}
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <div class="p-4 lg:p-6">
          <h2 class="text-sm font-bold text-slate-950">
            Settlement Ledger ({{ (ledgerEntries || []).length }})
          </h2>
          <p class="mb-3 mt-0.5 text-xs text-slate-600">
            Pencatatan otomatis setiap transaksi webhook atau simulasi mode test.
          </p>
          <div class="overflow-x-auto border-y border-slate-200">
            <table class="w-full border-collapse text-left text-xs">
              <thead>
                <tr
                  class="border-b border-slate-200 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
                >
                  <th class="px-3 py-2.5">Provider</th>
                  <th class="px-3 py-2.5">Produk</th>
                  <th class="px-3 py-2.5">Email</th>
                  <th class="px-3 py-2.5 text-right">Net</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-200">
                <tr v-if="!ledgerEntries || ledgerEntries.length === 0">
                  <td colspan="4" class="px-4 py-8 text-center text-slate-600">
                    Belum ada entri settlement dari webhook pembayaran.
                  </td>
                </tr>
                <tr v-for="e in ledgerEntries" :key="e.id" class="hover:bg-amber-50/40">
                  <td class="px-3 py-2.5 font-mono font-bold uppercase text-slate-950">
                    {{ e.provider }}
                  </td>
                  <td class="px-3 py-2.5 text-slate-700">{{ e.productName || e.appId }}</td>
                  <td class="px-3 py-2.5 text-slate-600">{{ e.customerEmail || "—" }}</td>
                  <td
                    class="px-3 py-2.5 text-right font-mono font-semibold tabular-nums"
                    :class="e.netAmountCents < 0 ? 'text-rose-700' : 'text-emerald-700'"
                  >
                    {{ formatCurrency(e.netAmountCents, e.currency) }}
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>
