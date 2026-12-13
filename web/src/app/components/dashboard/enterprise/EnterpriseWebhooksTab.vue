<script setup lang="ts">
import { ref } from "vue";
import { apiJson, copyText, extractApiError, formatTableDate } from "../../../lib/api";
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import BottomSheet from "../../common/BottomSheet.vue";

const showModal = ref(false);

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
  <div class="divide-y-2 divide-slate-950 bg-surface">
    <div
      class="flex flex-nowrap items-center justify-between gap-2 overflow-x-auto whitespace-nowrap bg-slate-50 px-4 py-2 lg:px-5"
    >
      <div class="flex min-w-0 items-center gap-2.5">
        <h3 class="truncate font-mono text-xs font-extrabold uppercase text-slate-950">
          Endpoints Terdaftar ({{ webhooks.length }})
        </h3>
      </div>
      <AppButton size="sm" variant="accent" class="shrink-0" @click="showModal = true"
        >+ Tambah Kait Web</AppButton
      >
    </div>

    <div v-if="createdWhSecret" class="bg-amber-50 px-4 py-3 font-mono text-xs lg:px-6">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <span class="font-bold text-slate-950"
          >HMAC Signing Secret (simpan sekarang): {{ createdWhSecret }}</span
        >
        <AppButton variant="secondary" size="sm" @click="copyStr(createdWhSecret, 'Secret disalin')"
          >Salin</AppButton
        >
      </div>
    </div>

    <div class="p-4 lg:p-6">
      <div
        v-if="webhooks.length === 0"
        class="rounded-none border border-[1.5px] border-dashed border-slate-950 bg-slate-50 p-6 text-center text-xs text-slate-600"
      >
        Belum ada outbound webhook.
      </div>
      <ul v-else class="divide-y divide-slate-200 border-2 border-slate-950 text-xs wa-cta-offset">
        <li
          v-for="w in webhooks"
          :key="w.id"
          class="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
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
              >Test Ping</AppButton
            >
            <AppButton variant="ghost" size="sm" @click="deleteWebhook(w.id)"
              ><span class="text-rose-700">Hapus</span></AppButton
            >
          </div>
        </li>
      </ul>
    </div>

    <BottomSheet
      :open="showModal"
      title="Tambah Webhook Outbound"
      maxWidth="lg"
      @close="showModal = false"
    >
      <form
        @submit.prevent="createWebhook().then(() => (showModal = false))"
        class="space-y-4 p-5 text-sm"
      >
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
        <div class="flex justify-end gap-2 pt-2">
          <AppButton variant="secondary" @click="showModal = false">Batal</AppButton>
          <AppButton type="submit" :loading="whBusy">Simpan</AppButton>
        </div>
      </form>
    </BottomSheet>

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
              <th class="px-3.5 py-2.5">Tanggal</th>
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
              <td class="px-3.5 py-2.5 whitespace-nowrap text-slate-600">
                {{ formatTableDate(d.createdAt) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>
