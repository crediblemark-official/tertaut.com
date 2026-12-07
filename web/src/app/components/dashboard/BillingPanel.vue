<script setup lang="ts">
import { ref } from "vue";

defineProps<{
  appId: string;
  connectors: any[];
}>();

const emit = defineEmits<{ refresh: [] }>();

const connProvider = ref("mayar");
const connSecret = ref("");
const connApiKey = ref("");
const connStatus = ref("");

async function saveBillingConnector() {
  connStatus.value = "Menyimpan...";
  try {
    const res = await fetch("/v1/billing-connectors", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        provider: connProvider.value,
        webhookSecret: connSecret.value,
        apiKey: connApiKey.value || undefined,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal menyimpan connector");
    connStatus.value = `Aktif (${data.provider} • ${data.track})`;
    connSecret.value = "";
    connApiKey.value = "";
    emit("refresh");
  } catch (e: any) {
    connStatus.value = e.message;
  }
}
</script>

<template>
  <div class="grid gap-10 lg:grid-cols-2">
    <form @submit.prevent="saveBillingConnector" class="space-y-3">
      <div>
        <h2 class="text-sm font-semibold text-slate-900">Konfigurasi Konektor 1-Klik</h2>
        <p class="mt-0.5 text-xs text-slate-500">
          Otomatis terbitkan atau cabut lisensi saat pembayaran sukses, refund, atau dispute.
        </p>
      </div>
      <select
        v-model="connProvider"
        class="min-h-[44px] w-full rounded-lg border border-slate-300 bg-white px-3 text-sm"
      >
        <option value="mayar">Mayar.id (Lokal ID — Indie tanpa PT/CV)</option>
        <option value="xendit">Xendit (Lokal ID — PT/CV)</option>
        <option value="midtrans">Midtrans (Lokal ID — PT/CV)</option>
        <option value="polar">Polar.sh (Global MoR — USD/EUR)</option>
        <option value="creem">Creem.io (Global MoR — USD/EUR)</option>
        <option value="paddle">Paddle (Global MoR — USD/EUR)</option>
        <option value="stripe">Stripe (Global)</option>
      </select>
      <input
        v-model="connSecret"
        required
        type="password"
        placeholder="Webhook Secret / Verification Token"
        class="min-h-[44px] w-full rounded-lg border border-slate-300 bg-white px-3 font-mono text-sm"
      />
      <input
        v-model="connApiKey"
        type="password"
        placeholder="API Key (opsional)"
        class="min-h-[44px] w-full rounded-lg border border-slate-300 bg-white px-3 font-mono text-sm"
      />
      <div class="flex flex-wrap items-center gap-3">
        <button
          type="submit"
          class="min-h-[44px] rounded-lg bg-slate-900 px-4 text-sm font-semibold text-white hover:bg-slate-800"
        >
          Simpan Konektor
        </button>
        <span role="status" aria-live="polite" class="text-xs text-slate-600">{{
          connStatus
        }}</span>
      </div>
    </form>

    <div class="space-y-4">
      <div>
        <h2 class="text-sm font-semibold text-slate-900">
          Webhook Endpoint &amp; Status ({{ connectors.length }})
        </h2>
        <p class="mt-0.5 text-xs text-slate-500">
          Tempel URL berikut ke dashboard payment gateway / MoR Anda.
        </p>
      </div>
      <code
        class="block rounded-lg border border-slate-200 bg-white p-3.5 font-mono text-xs text-slate-800"
      >
        POST /v1/webhooks/{{ connProvider }}/{{ appId }}
      </code>
      <p v-if="connectors.length === 0" class="text-xs text-slate-500">
        Belum ada konektor tersimpan.
      </p>
      <div v-else class="divide-y divide-slate-200 rounded-lg border border-slate-200 bg-white">
        <div
          v-for="c in connectors"
          :key="c.id"
          class="flex items-center justify-between px-4 py-3 text-xs"
        >
          <span class="font-semibold uppercase text-slate-900">{{ c.provider }}</span>
          <span class="font-mono text-slate-600"
            >{{ c.track }} • {{ c.enabled ? "Aktif" : "Nonaktif" }}</span
          >
        </div>
      </div>
    </div>
  </div>
</template>
