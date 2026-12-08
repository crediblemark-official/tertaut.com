<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";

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
  if (await copyText(fullWebhookUrl.value)) emit("toast", "URL webhook disalin");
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
    connStatus.value = `Aktif (${data.provider} · ${data.track})`;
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
    await apiJson(`/v1/billing-connectors/${encodeURIComponent(provider)}`, { method: "DELETE" });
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
  <div class="grid grid-cols-1 gap-6 bg-slate-100/60 p-4 lg:grid-cols-12 lg:p-6">
    <form
      @submit.prevent="saveBillingConnector"
      class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-5"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h2 class="flex items-center gap-2 text-sm font-bold text-slate-950">
            <AppIcon name="plug" :size="15" />
            <span>Konfigurasi Konektor</span>
          </h2>
          <p class="mt-0.5 text-xs text-slate-600">
            Terbitkan &amp; cabut lisensi otomatis dari event pembayaran.
          </p>
        </div>
        <AppBadge tone="warning">LOKAL &amp; GLOBAL</AppBadge>
      </div>

      <div class="space-y-1.5">
        <label for="bill-provider" class="block text-xs font-semibold text-slate-700">
          Provider Pembayaran / MoR
        </label>
        <select
          id="bill-provider"
          v-model="connProvider"
          class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 text-sm text-slate-950 focus:border-amber-600 focus:outline-none"
        >
          <option value="mayar">Mayar.id (Lokal ID — Indie tanpa PT/CV)</option>
          <option value="xendit">Xendit (Lokal ID — PT/CV)</option>
          <option value="midtrans">Midtrans (Lokal ID — PT/CV)</option>
          <option value="polar">Polar.sh (Global MoR — USD/EUR)</option>
          <option value="creem">Creem.io (Global MoR — USD/EUR)</option>
          <option value="paddle">Paddle (Global MoR — USD/EUR)</option>
          <option value="stripe">Stripe (Global)</option>
        </select>
      </div>

      <AppInput
        id="bill-secret"
        v-model="connSecret"
        type="password"
        label="Webhook Secret / Verification Token"
        placeholder="whsec_... atau verification token"
        mono
        required
      />

      <AppInput
        id="bill-apikey"
        v-model="connApiKey"
        type="password"
        label="API Key (Opsional — Hosted Checkout Live)"
        placeholder="sk_live_... / xnd_..."
        mono
      />

      <AppButton type="submit" block :loading="saving">Simpan</AppButton>

      <p
        v-if="connStatus"
        role="status"
        aria-live="polite"
        class="rounded-none border border-amber-200 bg-amber-50 px-3 py-2 font-mono text-xs text-amber-900"
      >
        {{ connStatus }}
      </p>
    </form>

    <section class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-7">
      <div>
        <h2 class="text-sm font-bold text-slate-950">
          Webhook Endpoint &amp; Konektor Aktif ({{ connectors.length }})
        </h2>
        <p class="mt-0.5 text-xs text-slate-600">
          Tempelkan URL listener ini ke dashboard payment gateway / MoR Anda.
        </p>
      </div>

      <div class="space-y-1.5">
        <span class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          Listener URL ({{ connProvider }})
        </span>
        <div
          class="flex items-center justify-between gap-2 rounded-none border-2 border-slate-950 bg-slate-50 px-3 py-2.5"
        >
          <code class="min-w-0 truncate font-mono text-xs font-semibold text-slate-900">
            POST {{ fullWebhookUrl }}
          </code>
          <AppButton variant="secondary" size="sm" class="shrink-0" @click="copyWebhookUrl">
            Salin
          </AppButton>
        </div>
      </div>

      <div
        v-if="connectors.length === 0"
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
      >
        Belum ada konektor pembayaran aktif.
      </div>

      <ul v-else class="divide-y divide-slate-200 border-y-2 border-slate-950 text-xs">
        <li
          v-for="c in connectors"
          :key="c.id"
          class="flex flex-wrap items-center justify-between gap-3 py-3"
        >
          <div class="flex flex-wrap items-center gap-2">
            <span class="font-mono text-xs font-bold uppercase text-slate-950">{{
              c.provider
            }}</span>
            <AppBadge>{{ c.track }}</AppBadge>
            <AppBadge :tone="c.enabled ? 'success' : 'neutral'">
              {{ c.enabled ? "AKTIF" : "NONAKTIF" }}
            </AppBadge>
          </div>
          <AppButton
            variant="ghost"
            size="sm"
            :disabled="deletingProvider === c.provider"
            @click="deleteConnector(c.provider)"
          >
            <span class="text-rose-700">{{
              deletingProvider === c.provider ? "Menghapus..." : "Hapus"
            }}</span>
          </AppButton>
        </li>
      </ul>
    </section>
  </div>
</template>
