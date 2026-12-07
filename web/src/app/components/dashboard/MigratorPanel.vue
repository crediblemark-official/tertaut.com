<script setup lang="ts">
import { ref } from "vue";

const props = defineProps<{ appId: string }>();
const emit = defineEmits<{ refresh: [] }>();

const mode = ref<"json" | "api">("json");
const source = ref<"lemon_squeezy" | "polar" | "keygen">("lemon_squeezy");
const migrationJson = ref(
  '[\n  { "licenseKey": "LS-OLD-1111-2222", "customerEmail": "user@example.com", "maxSeats": 3 }\n]'
);
const apiToken = ref("");
const accountId = ref("");
const status = ref("");

async function runImport() {
  status.value = "Mengimpor...";
  try {
    const endpoint = mode.value === "json" ? "/v1/migrator/import" : "/v1/migrator/pull";
    const body =
      mode.value === "json"
        ? { appId: props.appId, source: source.value, records: JSON.parse(migrationJson.value) }
        : {
            appId: props.appId,
            source: source.value,
            apiToken: apiToken.value,
            accountId: accountId.value || undefined,
          };

    const res = await fetch(endpoint, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    const data = await res.json();
    status.value = res.ok
      ? `Berhasil impor ${data.imported} kunci (dilewati: ${data.skippedExisting}).`
      : data?.error?.message || "Gagal impor";
    emit("refresh");
  } catch (e: any) {
    status.value = e.message;
  }
}
</script>

<template>
  <div class="rounded-xl border border-slate-200 bg-white p-6 space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="text-base font-semibold text-slate-900">1-Click Migrator (Tanpa Ganti Kunci)</h2>
      <div class="flex gap-2 text-xs">
        <button
          @click="mode = 'json'"
          :class="mode === 'json' ? 'bg-slate-900 text-white' : 'bg-slate-100 text-slate-700'"
          class="rounded px-2.5 py-1 font-medium"
        >
          JSON / CSV
        </button>
        <button
          @click="mode = 'api'"
          :class="mode === 'api' ? 'bg-slate-900 text-white' : 'bg-slate-100 text-slate-700'"
          class="rounded px-2.5 py-1 font-medium"
        >
          Tarik Langsung via API
        </button>
      </div>
    </div>

    <select v-model="source" class="rounded-lg border border-slate-300 px-3 py-2 text-sm">
      <option value="lemon_squeezy">Lemon Squeezy</option>
      <option value="polar">Polar.sh</option>
      <option value="keygen">Keygen</option>
    </select>

    <textarea
      v-if="mode === 'json'"
      v-model="migrationJson"
      rows="4"
      class="w-full rounded-lg border border-slate-300 p-3 font-mono text-xs"
    ></textarea>
    <div v-else class="grid gap-3 sm:grid-cols-2">
      <input
        v-model="apiToken"
        type="password"
        placeholder="API Token Penyedia Lama"
        class="rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs"
      />
      <input
        v-if="source === 'keygen'"
        v-model="accountId"
        placeholder="Keygen Account ID"
        class="rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs"
      />
    </div>

    <div class="flex items-center gap-4">
      <button
        @click="runImport"
        class="rounded-lg bg-amber-600 px-4 py-2 text-xs font-semibold text-white hover:bg-amber-700"
      >
        Impor Kunci Lama
      </button>
      <span class="text-xs text-slate-600">{{ status }}</span>
    </div>
  </div>
</template>
