<script setup lang="ts">
import { ref } from "vue";

const props = defineProps<{
  tab: "orders" | "payout" | "account";
  licenses: any[];
  connectors: any[];
  ledgerEntries?: any[];
  accountPlan?: any;
  userEmail?: string;
}>();

const emit = defineEmits<{ toast: [msg: string]; planUpdated: [] }>();
const statusFilter = ref("all");
const switchingPlan = ref(false);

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
    const res = await fetch("/v1/account/plan", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ planTier }),
    });
    if (!res.ok) throw new Error(await res.text());
    emit("toast", `Paket akun diperbarui ke ${planTier.toUpperCase()}`);
    emit("planUpdated");
  } catch (e: any) {
    emit("toast", e?.message || "Gagal memperbarui paket");
  } finally {
    switchingPlan.value = false;
  }
}

function copyGlobalKey() {
  navigator.clipboard.writeText("trt_live_endpoint_session_auth");
  emit("toast", "Info endpoint disalin");
}
</script>

<template>
  <!-- PESANAN -->
  <section v-if="tab === 'orders'" class="space-y-6">
    <div
      class="flex flex-col justify-between gap-3 border-b border-zinc-200 pb-4 sm:flex-row sm:items-end"
    >
      <div>
        <h1 class="text-lg font-semibold tracking-tight text-zinc-950">
          Pesanan &amp; Lisensi Terbit
        </h1>
        <p class="mt-0.5 text-xs text-zinc-500">
          Daftar seluruh kunci lisensi yang terbit dari MoR lokal, global, maupun manual.
        </p>
      </div>
      <select
        v-model="statusFilter"
        class="w-fit rounded border border-zinc-200 bg-white px-2.5 py-1.5 text-xs text-zinc-700"
      >
        <option value="all">Semua Status</option>
        <option value="ACTIVE">ACTIVE</option>
        <option value="REVOKED">REVOKED</option>
      </select>
    </div>

    <div class="overflow-x-auto border-y border-zinc-200">
      <table class="w-full border-collapse text-left text-xs">
        <thead>
          <tr
            class="border-b border-zinc-200 text-[11px] font-medium uppercase tracking-wider text-zinc-400"
          >
            <th class="px-2 py-2.5">Kunci</th>
            <th class="px-2 py-2.5">Email</th>
            <th class="px-2 py-2.5">App ID</th>
            <th class="px-2 py-2.5">Sumber</th>
            <th class="px-2 py-2.5 text-right">Status</th>
          </tr>
        </thead>
        <tbody class="divide-y divide-zinc-200/80">
          <tr
            v-for="l in licenses.filter((x) => statusFilter === 'all' || x.status === statusFilter)"
            :key="l.id"
            class="hover:bg-zinc-50"
          >
            <td class="px-2 py-2.5 font-mono font-medium text-zinc-950">{{ l.licenseKey }}</td>
            <td class="px-2 py-2.5 text-zinc-600">{{ l.customerEmail }}</td>
            <td class="px-2 py-2.5 font-mono text-zinc-500">{{ l.appId }}</td>
            <td class="px-2 py-2.5 font-mono text-zinc-500">
              {{ l.importedFrom || l.licenseType }}
            </td>
            <td
              class="px-2 py-2.5 text-right font-mono text-[11px]"
              :class="l.status === 'ACTIVE' ? 'text-emerald-700' : 'text-rose-600'"
            >
              {{ l.status }}
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>

  <!-- PAYOUT & LEDGER -->
  <section v-else-if="tab === 'payout'" class="space-y-6">
    <div class="border-b border-zinc-200 pb-4">
      <h1 class="text-lg font-semibold tracking-tight text-zinc-950">
        Payout &amp; Dual-Track Settlement
      </h1>
      <p class="mt-0.5 text-xs text-zinc-500">
        Konektor pembayaran lokal (IDR) &amp; global MoR (USD/EUR) serta ledger transaksi webhook.
      </p>
    </div>

    <div class="divide-y divide-zinc-200 border-b border-zinc-200 text-xs">
      <div v-if="connectors.length === 0" class="py-6 text-zinc-500">
        Belum ada konektor billing terhubung. Buka salah satu produk &rarr; tab
        <strong>Integrasi</strong> untuk menghubungkan Mayar.id, Xendit, Polar.sh, atau Creem.io.
      </div>
      <div v-for="c in connectors" :key="c.id" class="flex items-center justify-between py-3.5">
        <div>
          <div class="font-semibold uppercase text-zinc-950">{{ c.provider }}</div>
          <div class="mt-0.5 font-mono text-zinc-500">Track: {{ c.track }}</div>
        </div>
        <span
          class="font-mono font-medium"
          :class="c.enabled ? 'text-emerald-700' : 'text-zinc-400'"
        >
          {{ c.enabled ? "TERHUBUNG" : "NONAKTIF" }}
        </span>
      </div>
    </div>

    <div>
      <h2 class="mb-3 text-xs font-semibold uppercase tracking-wider text-zinc-500">
        Settlement Ledger ({{ (ledgerEntries || []).length }})
      </h2>
      <div class="overflow-x-auto border-y border-zinc-200">
        <table class="w-full border-collapse text-left text-xs">
          <thead>
            <tr
              class="border-b border-zinc-200 text-[11px] font-medium uppercase tracking-wider text-zinc-400"
            >
              <th class="px-2 py-2">Provider</th>
              <th class="px-2 py-2">Event</th>
              <th class="px-2 py-2">Email</th>
              <th class="px-2 py-2">Lisensi</th>
              <th class="px-2 py-2 text-right">Net</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-zinc-200/80">
            <tr v-if="!ledgerEntries || ledgerEntries.length === 0">
              <td colspan="5" class="px-2 py-6 text-center text-zinc-400">
                Belum ada entri settlement dari webhook pembayaran.
              </td>
            </tr>
            <tr v-for="e in ledgerEntries" :key="e.id" class="hover:bg-zinc-50">
              <td class="px-2 py-2 font-mono uppercase text-zinc-950">{{ e.provider }}</td>
              <td class="px-2 py-2 font-mono text-zinc-600">{{ e.eventType }}</td>
              <td class="px-2 py-2 text-zinc-600">{{ e.customerEmail || "—" }}</td>
              <td class="px-2 py-2 font-mono text-zinc-700">{{ e.licenseKey || "—" }}</td>
              <td
                class="px-2 py-2 text-right font-mono tabular-nums"
                :class="e.netAmountCents < 0 ? 'text-rose-600' : 'text-emerald-700'"
              >
                {{ e.netAmountCents }} {{ e.currency }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </section>

  <!-- AKUN & BILLING -->
  <section v-else class="max-w-3xl space-y-6">
    <div class="border-b border-zinc-200 pb-4">
      <h1 class="text-lg font-semibold tracking-tight text-zinc-950">Akun &amp; Billing Tertaut</h1>
      <p class="mt-0.5 text-xs text-zinc-500">
        Kelola paket langganan Tertaut, kuota aktivasi, dan informasi sesi akun.
      </p>
    </div>

    <div class="grid gap-3 sm:grid-cols-2">
      <div
        v-for="p in plans"
        :key="p.id"
        class="flex flex-col justify-between rounded border p-4 text-xs"
        :class="
          props.accountPlan?.planTier === p.id
            ? 'border-zinc-950 bg-zinc-50'
            : 'border-zinc-200 bg-white'
        "
      >
        <div>
          <div class="flex items-center justify-between">
            <span class="font-semibold text-zinc-950">{{ p.label }}</span>
            <span class="font-mono font-medium text-zinc-700">{{ p.price }}</span>
          </div>
          <p class="mt-1 text-[11px] text-zinc-500">{{ p.limit }}</p>
        </div>
        <button
          type="button"
          :disabled="switchingPlan || props.accountPlan?.planTier === p.id"
          @click="selectPlan(p.id)"
          class="mt-3 w-full rounded border px-2.5 py-1.5 text-[11px] font-medium transition-colors"
          :class="
            props.accountPlan?.planTier === p.id
              ? 'border-zinc-950 bg-zinc-950 text-white'
              : 'border-zinc-200 bg-white text-zinc-800 hover:bg-zinc-50'
          "
        >
          {{ props.accountPlan?.planTier === p.id ? "Paket Aktif" : "Pilih Paket" }}
        </button>
      </div>
    </div>

    <div class="divide-y divide-zinc-200 border-b border-zinc-200 text-xs">
      <div class="flex items-center justify-between py-3.5">
        <div>
          <div class="font-medium text-zinc-950">Email Akun</div>
          <div class="mt-0.5 text-zinc-500">{{ userEmail || "Vendor Workspace" }}</div>
        </div>
        <span class="font-mono text-emerald-700">TERVERIFIKASI</span>
      </div>
      <div class="flex items-center justify-between py-3.5">
        <div>
          <div class="font-medium text-zinc-950">Sesi API Control Plane</div>
          <div class="mt-0.5 font-mono text-zinc-500">better-auth cookie + Bearer</div>
        </div>
        <button
          type="button"
          @click="copyGlobalKey"
          class="rounded border border-zinc-200 px-2.5 py-1 text-xs hover:bg-zinc-50"
        >
          Salin Info
        </button>
      </div>
    </div>
  </section>
</template>
