<script setup lang="ts">
import { ref } from "vue";

defineProps<{
  tab: "orders" | "payout" | "account";
  licenses: any[];
  connectors: any[];
  userEmail?: string;
}>();

const emit = defineEmits<{ toast: [msg: string] }>();
const statusFilter = ref("all");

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

  <!-- PAYOUT -->
  <section v-else-if="tab === 'payout'" class="space-y-6">
    <div class="border-b border-zinc-200 pb-4">
      <h1 class="text-lg font-semibold tracking-tight text-zinc-950">
        Payout &amp; Dual-Track Settlement
      </h1>
      <p class="mt-0.5 text-xs text-zinc-500">
        Ringkasan konektor pembayaran lokal (IDR) dan global MoR (USD/EUR) yang aktif.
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
  </section>

  <!-- AKUN & BILLING -->
  <section v-else class="max-w-2xl space-y-6">
    <div class="border-b border-zinc-200 pb-4">
      <h1 class="text-lg font-semibold tracking-tight text-zinc-950">Akun &amp; Billing Tertaut</h1>
      <p class="mt-0.5 text-xs text-zinc-500">
        Kelola paket langganan Tertaut dan informasi sesi akun.
      </p>
    </div>

    <div class="divide-y divide-zinc-200 border-b border-zinc-200 text-xs">
      <div class="flex items-center justify-between py-3.5">
        <div>
          <div class="font-medium text-zinc-950">Email Akun</div>
          <div class="mt-0.5 text-zinc-500">{{ userEmail || "Vendor Workspace" }}</div>
        </div>
        <span class="font-mono font-medium text-emerald-700">TERAUTENTIKASI</span>
      </div>
      <div class="flex items-center justify-between py-3.5">
        <div>
          <div class="font-medium text-zinc-950">Paket Saat Ini</div>
          <div class="mt-0.5 text-zinc-500">Indie Pro ($29/bln — hingga 2.500 aktivasi aktif)</div>
        </div>
        <span class="font-mono font-medium text-emerald-700">AKTIF</span>
      </div>
      <div class="flex items-center justify-between gap-4 py-3.5">
        <div class="min-w-0">
          <div class="font-medium text-zinc-950">Auth Session Engine</div>
          <div class="mt-0.5 truncate font-mono text-zinc-500">better-auth.rs (/api/auth/*)</div>
        </div>
        <button
          @click="copyGlobalKey"
          class="shrink-0 rounded border border-zinc-200 px-2.5 py-1 text-zinc-700 hover:border-zinc-400"
        >
          Salin
        </button>
      </div>
    </div>
  </section>
</template>
