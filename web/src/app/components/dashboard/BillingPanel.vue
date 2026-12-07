<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../lib/api";

const props = defineProps<{
  appId: string;
  connectors: any[];
}>();

const emit = defineEmits<{
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const connProvider = ref("mayar");
const connSecret = ref("");
const connApiKey = ref("");
const connStatus = ref("");
const saving = ref(false);
const deletingProvider = ref<string | null>(null);

const fullWebhookUrl = computed(() => {
  const origin = typeof window !== "undefined" ? window.location.origin : "";
  return `${origin}/v1/webhooks/${connProvider.value}/${props.appId}`;
});

async function copyWebhookUrl() {
  if (await copyText(fullWebhookUrl.value)) {
    emit("toast", "URL webhook disalin");
  }
}

async function saveBillingConnector() {
  saving.value = true;
  connStatus.value = "Menyimpan...";
  try {
    const data = await apiJson<any>("/v1/billing-connectors", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        provider: connProvider.value,
        webhookSecret: connSecret.value,
        apiKey: connApiKey.value || undefined,
      }),
    });
    connStatus.value = `Aktif (${data.provider} • ${data.track})`;
    connSecret.value = "";
    connApiKey.value = "";
    emit("toast", `Konektor ${data.provider} tersimpan`);
    emit("refresh");
  } catch (e: any) {
    const msg = extractApiError(e?.message, "Gagal menyimpan connector");
    connStatus.value = msg;
    emit("toast", msg, "error");
  } finally {
    saving.value = false;
  }
}

async function deleteConnector(provider: string) {
  deletingProvider.value = provider;
  try {
    await apiJson(`/v1/billing-connectors/${encodeURIComponent(provider)}`, {
      method: "DELETE",
    });
    emit("toast", `Konektor ${provider} dihapus`);
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus konektor"), "error");
  } finally {
    deletingProvider.value = null;
  }
}
</script>

<template>
  <div class="grid gap-8 lg:grid-cols-2">
    <form @submit.prevent="saveBillingConnector" class="brutal-card space-y-3 p-5">
      <div class="border-b border-zinc-900/15 pb-3">
        <h2 class="text-sm font-bold text-zinc-950">Konfigurasi Konektor 1-Klik</h2>
        <p class="mt-0.5 text-xs text-zinc-600">
          Otomatis terbitkan atau cabut lisensi saat pembayaran sukses, refund, atau dispute.
        </p>
      </div>
      <div>
        <label for="bill-provider" class="mb-1 block text-xs font-semibold text-zinc-800">
          Provider Pembayaran / MoR
        </label>
        <select id="bill-provider" v-model="connProvider" class="brutal-input min-h-[44px]">
          <option value="mayar">Mayar.id (Lokal ID — Indie tanpa PT/CV)</option>
          <option value="xendit">Xendit (Lokal ID — PT/CV)</option>
          <option value="midtrans">Midtrans (Lokal ID — PT/CV)</option>
          <option value="polar">Polar.sh (Global MoR — USD/EUR)</option>
          <option value="creem">Creem.io (Global MoR — USD/EUR)</option>
          <option value="paddle">Paddle (Global MoR — USD/EUR)</option>
          <option value="stripe">Stripe (Global)</option>
        </select>
      </div>
      <div>
        <label for="bill-secret" class="mb-1 block text-xs font-semibold text-zinc-800">
          Webhook Secret / Verification Token
        </label>
        <input
          id="bill-secret"
          v-model="connSecret"
          required
          type="password"
          placeholder="whsec_... atau verification token"
          class="brutal-input min-h-[44px] font-mono"
        />
      </div>
      <div>
        <label for="bill-apikey" class="mb-1 block text-xs font-semibold text-zinc-800">
          API Key (Opsional — untuk Hosted Checkout Live)
        </label>
        <input
          id="bill-apikey"
          v-model="connApiKey"
          type="password"
          placeholder="sk_live_... / xnd_..."
          class="brutal-input min-h-[44px] font-mono"
        />
      </div>
      <div class="flex flex-wrap items-center gap-3 pt-1">
        <button type="submit" :disabled="saving" class="brutal-btn min-h-[44px]">
          {{ saving ? "Menyimpan..." : "Simpan Konektor" }}
        </button>
        <span role="status" aria-live="polite" class="text-xs text-zinc-600">{{ connStatus }}</span>
      </div>
    </form>

    <div class="space-y-4">
      <div class="border-b border-zinc-900/15 pb-3">
        <h2 class="text-sm font-bold text-zinc-950">
          Webhook Endpoint &amp; Status ({{ connectors.length }})
        </h2>
        <p class="mt-0.5 text-xs text-zinc-600">
          Tempel URL berikut ke dashboard payment gateway / MoR Anda.
        </p>
      </div>
      <div class="flex items-center justify-between gap-2 border-2 border-zinc-950 bg-zinc-50 p-3">
        <code class="truncate font-mono text-xs font-semibold text-zinc-950">
          POST {{ fullWebhookUrl }}
        </code>
        <button
          type="button"
          @click="copyWebhookUrl"
          class="brutal-btn-secondary min-h-[36px] shrink-0 px-2.5 py-1"
        >
          Salin URL
        </button>
      </div>
      <p v-if="connectors.length === 0" class="text-xs text-zinc-500">
        Belum ada konektor tersimpan.
      </p>
      <div v-else class="divide-y divide-zinc-900/15 border-2 border-zinc-950 bg-white">
        <div
          v-for="c in connectors"
          :key="c.id"
          class="flex items-center justify-between gap-3 px-4 py-3 text-xs"
        >
          <div>
            <span class="font-bold uppercase text-zinc-950">{{ c.provider }}</span>
            <span class="ml-2 font-mono text-[11px] text-zinc-500">
              {{ c.track }} · {{ c.enabled ? "Aktif" : "Nonaktif" }}
            </span>
          </div>
          <button
            type="button"
            :disabled="deletingProvider === c.provider"
            @click="deleteConnector(c.provider)"
            class="text-xs font-semibold text-rose-600 hover:underline disabled:opacity-50"
          >
            {{ deletingProvider === c.provider ? "Menghapus..." : "Hapus" }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
