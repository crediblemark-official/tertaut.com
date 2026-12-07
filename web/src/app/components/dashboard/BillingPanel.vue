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
  <div class="grid gap-6 md:grid-cols-2">
    <form
      @submit.prevent="saveBillingConnector"
      class="rounded-xl border border-slate-200 bg-white p-6 space-y-3"
    >
      <h2 class="text-base font-semibold text-slate-900">Konfigurasi Konektor 1-Klik</h2>
      <select
        v-model="connProvider"
        class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm"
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
        class="w-full rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs"
      />
      <input
        v-model="connApiKey"
        type="password"
        placeholder="API Key (opsional)"
        class="w-full rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs"
      />
      <div class="flex items-center gap-3">
        <button
          type="submit"
          class="rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white"
        >
          Simpan Konektor
        </button>
        <span class="text-xs text-slate-600">{{ connStatus }}</span>
      </div>
    </form>

    <div class="rounded-xl border border-slate-200 bg-white p-6 space-y-4">
      <h2 class="text-base font-semibold text-slate-900">
        Webhook Endpoint &amp; Status ({{ connectors.length }})
      </h2>
      <code class="block rounded-lg bg-slate-100 p-3 font-mono text-xs text-slate-800">
        POST /v1/webhooks/{{ connProvider }}/{{ appId }}
      </code>
      <ul class="space-y-2 text-xs">
        <li
          v-for="c in connectors"
          :key="c.id"
          class="flex justify-between rounded bg-slate-50 p-2"
        >
          <span class="font-semibold uppercase">{{ c.provider }}</span>
          <span class="font-mono text-slate-600"
            >{{ c.track }} • {{ c.enabled ? "Aktif" : "Nonaktif" }}</span
          >
        </li>
      </ul>
    </div>
  </div>
</template>
