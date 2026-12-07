<script setup lang="ts">
import { computed, ref } from "vue";
import AppIcon from "../AppIcon.vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../../lib/api";

const props = defineProps<{
  tab: "orders" | "payout" | "account";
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
const statusFilter = ref("all");
const orderSearch = ref("");
const switchingPlan = ref(false);
const payoutDestType = ref("bank_local");
const payoutDestLabel = ref("");
const payoutAmount = ref(100000);
const requestingPayout = ref(false);

const productNameById = computed(() => {
  const map: Record<string, string> = {};
  for (const p of props.products || []) {
    map[p.id] = p.name;
  }
  return map;
});

const filteredOrders = computed(() => {
  const q = orderSearch.value.trim().toLowerCase();
  return props.licenses.filter((l) => {
    const matchStatus = statusFilter.value === "all" || l.status === statusFilter.value;
    const matchQ =
      !q ||
      String(l.licenseKey || "")
        .toLowerCase()
        .includes(q) ||
      String(l.customerEmail || "")
        .toLowerCase()
        .includes(q) ||
      String(l.appId || "")
        .toLowerCase()
        .includes(q);
    return matchStatus && matchQ;
  });
});

async function copyOrderKey(key: string) {
  if (await copyText(key)) {
    emit("toast", `Kunci ${key} disalin`);
  }
}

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

const plans = [
  { id: "free", label: "Free", price: "$0/bln", limit: "250 aktivasi · 1 produk" },
  {
    id: "indie_pro",
    label: "Indie Pro",
    price: "$29/bln",
    limit: "2.500 aktivasi · Floating + Metering",
  },
  {
    id: "scale",
    label: "Scale",
    price: "$99/bln",
    limit: "15.000 aktivasi · Custom Domain + Reseller",
  },
  {
    id: "enterprise",
    label: "Enterprise",
    price: "$399/bln",
    limit: "Unlimited · SAML SSO + Self-Hosted",
  },
];

async function selectPlan(planTier: string) {
  switchingPlan.value = true;
  try {
    await apiJson("/v1/account/plan", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ planTier }),
    });
    emit("toast", `Paket akun diperbarui ke ${planTier.toUpperCase()}`);
    emit("planUpdated");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal memperbarui paket"), "error");
  } finally {
    switchingPlan.value = false;
  }
}
</script>

<template>
  <!-- PESANAN -->
  <section v-if="tab === 'orders'" class="space-y-6">
    <div
      class="flex flex-col justify-between gap-3 border-b border-zinc-900/15 pb-4 sm:flex-row sm:items-end"
    >
      <div>
        <h1 class="text-lg font-bold tracking-tight text-zinc-950">Pesanan &amp; Lisensi Terbit</h1>
        <p class="mt-0.5 text-xs text-zinc-600">
          Daftar seluruh kunci lisensi yang terbit dari MoR lokal, global, maupun manual.
        </p>
      </div>
      <div class="flex flex-wrap items-center gap-2">
        <input
          v-model="orderSearch"
          type="search"
          placeholder="Cari kunci / email..."
          class="brutal-input w-48"
        />
        <select v-model="statusFilter" class="brutal-input w-fit">
          <option value="all">Semua Status</option>
          <option value="ACTIVE">ACTIVE</option>
          <option value="REVOKED">REVOKED</option>
        </select>
      </div>
    </div>

    <div class="overflow-x-auto border-2 border-zinc-950 bg-white shadow-[3px_3px_0_#09090b]">
      <table class="w-full min-w-[640px] border-collapse text-left text-xs">
        <thead>
          <tr
            class="border-b border-zinc-900/15 bg-zinc-50 font-mono text-[11px] font-bold uppercase tracking-wider text-zinc-500"
          >
            <th class="px-3 py-3">Kunci</th>
            <th class="px-3 py-3">Email</th>
            <th class="px-3 py-3">Produk</th>
            <th class="px-3 py-3">Sumber</th>
            <th class="px-3 py-3 text-right">Status</th>
            <th class="px-3 py-3 text-right">Kelola</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-zinc-900/15">
          <tr v-if="filteredOrders.length === 0">
            <td colspan="6" class="px-3 py-8 text-center text-zinc-500">
              Belum ada pesanan atau lisensi yang cocok dengan filter.
            </td>
          </tr>
          <tr v-for="l in filteredOrders" :key="l.id" class="hover:bg-amber-50/50">
            <td class="px-3 py-3 font-mono font-semibold text-zinc-950">
              <div class="inline-flex items-center gap-1.5">
                <span>{{ l.licenseKey }}</span>
                <button
                  type="button"
                  @click="copyOrderKey(l.licenseKey)"
                  class="p-1 text-zinc-400 hover:text-zinc-950"
                  title="Salin kunci"
                >
                  <AppIcon name="copy" :size="12" />
                </button>
              </div>
            </td>
            <td class="px-3 py-3 text-zinc-700">{{ l.customerEmail }}</td>
            <td class="px-3 py-3 font-medium text-zinc-900">
              {{ productNameById[l.appId] || l.appId }}
            </td>
            <td class="px-3 py-3 font-mono text-zinc-500">
              {{ l.importedFrom || l.licenseType }}
            </td>
            <td class="px-3 py-3 text-right">
              <span
                class="border px-1.5 py-0.5 font-mono text-[10px] font-bold"
                :class="
                  l.status === 'ACTIVE'
                    ? 'border-zinc-950 bg-emerald-200 text-zinc-950'
                    : 'border-zinc-950 bg-rose-200 text-rose-950'
                "
              >
                {{ l.status }}
              </span>
            </td>
            <td class="px-3 py-3 text-right">
              <button
                type="button"
                @click="emit('openProduct', l.appId)"
                class="text-xs font-semibold text-zinc-950 underline hover:text-amber-700"
              >
                Kelola &rarr;
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>

  <!-- PAYOUT & LEDGER -->
  <section v-else-if="tab === 'payout'" class="space-y-6">
    <div class="border-b border-zinc-900/15 pb-4">
      <h1 class="text-lg font-bold tracking-tight text-zinc-950">
        Payout &amp; Dual-Track Settlement
      </h1>
      <p class="mt-0.5 text-xs text-zinc-600">
        Konektor pembayaran lokal (IDR) &amp; global MoR (USD/EUR) serta ledger transaksi webhook.
      </p>
    </div>

    <div
      class="grid grid-cols-1 divide-y divide-zinc-900/15 border-2 border-zinc-950 bg-white text-xs shadow-[3px_3px_0_#09090b] sm:grid-cols-2 sm:divide-x sm:divide-y-0"
    >
      <div class="p-4">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
          Saldo Siap Cair
        </div>
        <div class="mt-1 font-mono text-xl font-bold tabular-nums text-emerald-700">
          {{ formatCurrency(props.payoutSummary?.availableCents ?? 0, "IDR") }}
        </div>
      </div>
      <div class="p-4">
        <div class="font-mono text-[11px] font-semibold uppercase tracking-wider text-zinc-500">
          Pending Settlement (24j)
        </div>
        <div class="mt-1 font-mono text-xl font-bold tabular-nums text-zinc-800">
          {{ formatCurrency(props.payoutSummary?.pendingSettlementCents ?? 0, "IDR") }}
        </div>
      </div>
    </div>

    <form
      @submit.prevent="submitPayout"
      class="brutal-panel flex flex-wrap items-end gap-3 p-4 text-xs"
    >
      <div>
        <label for="payout-type" class="mb-1 block font-semibold text-zinc-700">Jalur</label>
        <select id="payout-type" v-model="payoutDestType" class="brutal-input w-40">
          <option value="bank_local">Bank Lokal (IDR)</option>
          <option value="usdc">USDC Wallet</option>
        </select>
      </div>
      <div class="min-w-[200px] flex-1">
        <label for="payout-dest" class="mb-1 block font-semibold text-zinc-700">
          Nomor Rekening / Wallet
        </label>
        <input
          id="payout-dest"
          v-model="payoutDestLabel"
          required
          placeholder="BCA 1234567890 / 0x..."
          class="brutal-input"
        />
      </div>
      <div>
        <label for="payout-amount" class="mb-1 block font-semibold text-zinc-700">
          Nominal ({{ payoutDestType === "usdc" ? "USDC cents" : "IDR" }})
        </label>
        <input
          id="payout-amount"
          v-model.number="payoutAmount"
          type="number"
          min="1"
          class="brutal-input w-36 font-mono"
        />
      </div>
      <button type="submit" :disabled="requestingPayout" class="brutal-btn">
        {{ requestingPayout ? "Mengirim..." : "Ajukan Payout" }}
      </button>
    </form>

    <div class="border-2 border-zinc-950 bg-white text-xs shadow-[2px_2px_0_#09090b]">
      <div v-if="connectors.length === 0" class="p-4 text-zinc-600">
        Belum ada konektor billing terhubung. Buka salah satu produk &rarr; tab
        <strong>Integrasi</strong> untuk menghubungkan Mayar.id, Xendit, Polar.sh, atau Creem.io.
      </div>
      <div v-else class="divide-y divide-zinc-900/15">
        <div
          v-for="c in connectors"
          :key="c.id"
          class="flex items-center justify-between px-4 py-3"
        >
          <div>
            <div class="font-bold uppercase text-zinc-950">{{ c.provider }}</div>
            <div class="mt-0.5 font-mono text-zinc-500">Track: {{ c.track }}</div>
          </div>
          <span
            class="border px-2 py-0.5 font-mono text-[10px] font-bold"
            :class="
              c.enabled
                ? 'border-zinc-950 bg-emerald-200 text-zinc-950'
                : 'border-zinc-300 bg-zinc-100 text-zinc-500'
            "
          >
            {{ c.enabled ? "TERHUBUNG" : "NONAKTIF" }}
          </span>
        </div>
      </div>
    </div>

    <div v-if="(props.payoutSummary?.payouts || []).length > 0">
      <h2 class="mb-3 font-mono text-xs font-bold uppercase tracking-wider text-zinc-600">
        Riwayat Pencairan ({{ props.payoutSummary.payouts.length }})
      </h2>
      <div class="overflow-x-auto border-2 border-zinc-950 bg-white">
        <table class="w-full border-collapse text-left text-xs">
          <thead>
            <tr
              class="border-b border-zinc-900/15 bg-zinc-50 font-mono text-[11px] font-bold uppercase text-zinc-500"
            >
              <th class="px-3 py-2.5">Jalur</th>
              <th class="px-3 py-2.5">Tujuan</th>
              <th class="px-3 py-2.5">Nominal</th>
              <th class="px-3 py-2.5 text-right">Status</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-zinc-900/15">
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

    <div>
      <h2 class="mb-3 font-mono text-xs font-bold uppercase tracking-wider text-zinc-600">
        Settlement Ledger ({{ (ledgerEntries || []).length }})
      </h2>
      <div class="overflow-x-auto border-2 border-zinc-950 bg-white">
        <table class="w-full border-collapse text-left text-xs">
          <thead>
            <tr
              class="border-b border-zinc-900/15 bg-zinc-50 font-mono text-[11px] font-bold uppercase text-zinc-500"
            >
              <th class="px-3 py-2.5">Provider</th>
              <th class="px-3 py-2.5">Produk</th>
              <th class="px-3 py-2.5">Email</th>
              <th class="px-3 py-2.5">Lisensi</th>
              <th class="px-3 py-2.5 text-right">Fee</th>
              <th class="px-3 py-2.5 text-right">Net</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-zinc-900/15">
            <tr v-if="!ledgerEntries || ledgerEntries.length === 0">
              <td colspan="6" class="px-3 py-6 text-center text-zinc-500">
                Belum ada entri settlement dari webhook pembayaran.
              </td>
            </tr>
            <tr v-for="e in ledgerEntries" :key="e.id" class="hover:bg-amber-50/40">
              <td class="px-3 py-2.5 font-mono font-bold uppercase text-zinc-950">
                {{ e.provider }}
              </td>
              <td class="px-3 py-2.5 text-zinc-700">{{ e.productName || e.appId }}</td>
              <td class="px-3 py-2.5 text-zinc-600">{{ e.customerEmail || "—" }}</td>
              <td class="px-3 py-2.5 font-mono text-zinc-700">{{ e.licenseKey || "—" }}</td>
              <td class="px-3 py-2.5 text-right font-mono tabular-nums text-zinc-500">
                {{ formatCurrency(e.feeCents || 0, e.currency) }}
              </td>
              <td
                class="px-3 py-2.5 text-right font-mono font-semibold tabular-nums"
                :class="e.netAmountCents < 0 ? 'text-rose-600' : 'text-emerald-700'"
              >
                {{ formatCurrency(e.netAmountCents, e.currency) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </section>

  <!-- AKUN & BILLING -->
  <section v-else class="max-w-3xl space-y-6">
    <div class="flex flex-wrap items-end justify-between gap-2 border-b border-zinc-900/15 pb-4">
      <div>
        <h1 class="text-lg font-bold tracking-tight text-zinc-950">Akun &amp; Billing Tertaut</h1>
        <p class="mt-0.5 text-xs text-zinc-600">
          Kelola paket langganan Tertaut, kuota aktivasi, dan informasi sesi akun.
        </p>
      </div>
      <span v-if="props.accountPlan?.sandboxMode" class="brutal-badge-sandbox">
        SANDBOX PLAN SWITCH AKTIF
      </span>
    </div>

    <div class="grid gap-4 sm:grid-cols-2">
      <div
        v-for="p in plans"
        :key="p.id"
        class="flex flex-col justify-between border-2 p-4 text-xs transition"
        :class="
          props.accountPlan?.planTier === p.id
            ? 'border-zinc-950 bg-amber-50 shadow-[3px_3px_0_#09090b]'
            : 'border-zinc-900/20 bg-white'
        "
      >
        <div>
          <div class="flex items-center justify-between">
            <span class="text-sm font-bold text-zinc-950">{{ p.label }}</span>
            <span class="font-mono font-bold text-zinc-900">{{ p.price }}</span>
          </div>
          <p class="mt-1 text-[11px] text-zinc-600">{{ p.limit }}</p>
        </div>
        <button
          type="button"
          :disabled="switchingPlan || props.accountPlan?.planTier === p.id"
          @click="selectPlan(p.id)"
          class="mt-4 w-full"
          :class="
            props.accountPlan?.planTier === p.id ? 'brutal-btn-amber' : 'brutal-btn-secondary'
          "
        >
          {{ props.accountPlan?.planTier === p.id ? "Paket Aktif" : "Pilih Paket" }}
        </button>
      </div>
    </div>

    <div class="divide-y divide-zinc-900/15 border-2 border-zinc-950 bg-white text-xs">
      <div class="flex items-center justify-between p-4">
        <div>
          <div class="font-semibold text-zinc-950">Email Akun</div>
          <div class="mt-0.5 text-zinc-600">{{ userEmail || "Vendor Workspace" }}</div>
        </div>
        <span
          class="border px-2 py-0.5 font-mono text-[10px] font-bold"
          :class="
            emailVerified
              ? 'border-zinc-950 bg-emerald-200 text-zinc-950'
              : 'border-zinc-950 bg-amber-200 text-zinc-950'
          "
        >
          {{ emailVerified ? "TERVERIFIKASI" : "BELUM VERIFIKASI" }}
        </span>
      </div>
      <div class="flex items-center justify-between p-4">
        <div>
          <div class="font-semibold text-zinc-950">Autentikasi Control Plane</div>
          <div class="mt-0.5 font-mono text-zinc-500">
            Session Cookie (Dashboard) · Per-Product API Key (S2S)
          </div>
        </div>
      </div>
    </div>
  </section>
</template>
