<script setup lang="ts">
import { ref } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";

const props = defineProps<{
  appId: string;
  webhooks: any[];
  deliveries: any[];
}>();

const emit = defineEmits<{
  toast: [msg: string, variant?: "success" | "error"];
  reload: [];
}>();

const whUrl = ref("");
const whFilter = ref("*");
const whBusy = ref(false);
const testingWhId = ref<string | null>(null);
const createdWhSecret = ref("");

async function copyStr(val: string, msg: string) {
  if (await copyText(val)) emit("toast", msg);
}

async function createWebhook() {
  whBusy.value = true;
  createdWhSecret.value = "";
  try {
    const res = await apiJson<any>("/v1/outbound-webhooks", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        targetUrl: whUrl.value.trim(),
        eventFilter: whFilter.value.trim() || "*",
      }),
    });
    createdWhSecret.value = res.secret || "";
    whUrl.value = "";
    emit("toast", "Outbound webhook ditambahkan");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menambah webhook"), "error");
  } finally {
    whBusy.value = false;
  }
}

async function testWebhook(id: string) {
  testingWhId.value = id;
  try {
    const res = await apiJson<any>(`/v1/outbound-webhooks/${encodeURIComponent(id)}/test`, {
      method: "POST",
    });
    emit(
      "toast",
      `Test webhook: ${res.status}${res.responseCode ? ` (${res.responseCode})` : ""}`,
      res.status === "DELIVERED" ? "success" : "error"
    );
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menguji webhook"), "error");
  } finally {
    testingWhId.value = null;
  }
}

async function deleteWebhook(id: string) {
  try {
    await apiJson(`/v1/outbound-webhooks/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", "Webhook dihapus");
    emit("reload");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus webhook"), "error");
  }
}
</script>

<template>
  <div class="divide-y-2 divide-slate-950 bg-slate-100/60">
    <div class="grid grid-cols-1 gap-6 p-4 lg:grid-cols-12 lg:p-6">
      <form
        @submit.prevent="createWebhook"
        class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-5"
      >
        <div class="flex items-center justify-between gap-2">
          <div>
            <h3 class="flex items-center gap-2 text-sm font-bold text-slate-950">
              <AppIcon name="plug" :size="15" />
              <span>Tambah Webhook Outbound</span>
            </h3>
            <p class="mt-0.5 text-xs text-slate-600">Notifikasi real-time bertanda tangan HMAC.</p>
          </div>
          <AppBadge tone="warning">BETA</AppBadge>
        </div>

        <AppInput
          id="wh-url"
          v-model="whUrl"
          type="url"
          label="Target Endpoint URL"
          placeholder="https://api.anda.com/webhooks/tertaut"
          mono
          required
        />
        <AppInput
          id="wh-filter"
          v-model="whFilter"
          label="Filter Event"
          placeholder="* atau license.issued,license.revoked"
          mono
        />
        <AppButton type="submit" block :loading="whBusy">Simpan</AppButton>

        <div
          v-if="createdWhSecret"
          class="rounded-none border border-amber-200 bg-amber-50 p-3 font-mono text-xs"
        >
          <div class="font-bold text-slate-950">HMAC Signing Secret (simpan sekarang):</div>
          <div class="mt-1.5 flex items-center justify-between gap-2">
            <span class="truncate font-semibold">{{ createdWhSecret }}</span>
            <AppButton
              variant="secondary"
              size="sm"
              @click="copyStr(createdWhSecret, 'Secret disalin')"
              >Salin</AppButton
            >
          </div>
        </div>
      </form>

      <div class="space-y-4 border-2 border-slate-950 bg-surface p-5 wa-cta-offset lg:col-span-7">
        <div>
          <h3 class="text-sm font-bold text-slate-950">
            Endpoints Terdaftar ({{ webhooks.length }})
          </h3>
          <p class="text-xs text-slate-600">
            Uji koneksi target atau hapus listener yang tidak digunakan.
          </p>
        </div>

        <div
          v-if="webhooks.length === 0"
          class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
        >
          Belum ada outbound webhook.
        </div>

        <ul v-else class="divide-y divide-slate-200 border-y-2 border-slate-950 text-xs">
          <li
            v-for="w in webhooks"
            :key="w.id"
            class="flex flex-wrap items-center justify-between gap-3 py-3"
          >
            <div class="min-w-0 space-y-1">
              <div class="truncate font-mono font-semibold text-slate-950">{{ w.targetUrl }}</div>
              <AppBadge>Event: {{ w.eventFilter }}</AppBadge>
            </div>
            <div class="flex shrink-0 items-center gap-2">
              <AppButton
                variant="secondary"
                size="sm"
                :loading="testingWhId === w.id"
                @click="testWebhook(w.id)"
              >
                Test Ping
              </AppButton>
              <AppButton variant="ghost" size="sm" @click="deleteWebhook(w.id)">
                <span class="text-rose-700">Hapus</span>
              </AppButton>
            </div>
          </li>
        </ul>
      </div>
    </div>

    <div class="space-y-3 p-4 lg:p-6">
      <h3 class="text-sm font-bold text-slate-950">Riwayat Pengiriman ({{ deliveries.length }})</h3>
      <div
        v-if="deliveries.length === 0"
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
      >
        Belum ada log pengiriman webhook.
      </div>
      <div v-else class="overflow-x-auto border-y border-slate-200 text-xs">
        <table class="w-full text-left">
          <thead
            class="border-b border-slate-200 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
          >
            <tr>
              <th class="px-3.5 py-2.5">Event</th>
              <th class="px-3.5 py-2.5">Status</th>
              <th class="px-3.5 py-2.5">HTTP</th>
              <th class="px-3.5 py-2.5">Percobaan</th>
              <th class="px-3.5 py-2.5">Error</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-200 font-mono">
            <tr v-for="d in deliveries" :key="d.id">
              <td class="px-3.5 py-2.5 font-semibold text-slate-950">{{ d.eventType }}</td>
              <td class="px-3.5 py-2.5">
                <AppBadge
                  variant="signal"
                  :tone="d.status === 'DELIVERED' ? 'success' : 'danger'"
                  >{{ d.status }}</AppBadge
                >
              </td>
              <td class="px-3.5 py-2.5 tabular-nums">{{ d.responseCode ?? "—" }}</td>
              <td class="px-3.5 py-2.5 tabular-nums">{{ d.attempts }}x</td>
              <td class="px-3.5 py-2.5 text-rose-700">{{ d.lastError || "—" }}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>
