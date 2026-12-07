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
  <div class="max-w-3xl space-y-5">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h2 class="text-sm font-semibold text-slate-900">1-Click Migrator (Tanpa Ganti Kunci)</h2>
        <p class="mt-0.5 text-xs text-slate-500">
          Pertahankan seluruh string kunci lama agar pelanggan tidak perlu re-registrasi.
        </p>
      </div>
      <div class="flex gap-2 text-xs">
        <button
          @click="mode = 'json'"
          :class="
            mode === 'json'
              ? 'bg-slate-900 text-white'
              : 'bg-white border border-slate-200 text-slate-700'
          "
          class="min-h-[38px] rounded-lg px-3 font-medium"
        >
          JSON / CSV
        </button>
        <button
          @click="mode = 'api'"
          :class="
            mode === 'api'
              ? 'bg-slate-900 text-white'
              : 'bg-white border border-slate-200 text-slate-700'
          "
          class="min-h-[38px] rounded-lg px-3 font-medium"
        >
          Tarik via API
        </button>
      </div>
    </div>

    <select
      v-model="source"
      class="min-h-[44px] rounded-lg border border-slate-300 bg-white px-3 text-sm"
    >
      <option value="lemon_squeezy">Lemon Squeezy</option>
      <option value="polar">Polar.sh</option>
      <option value="keygen">Keygen</option>
    </select>

    <textarea
      v-if="mode === 'json'"
      v-model="migrationJson"
      rows="6"
      class="w-full rounded-lg border border-slate-300 bg-white p-3 font-mono text-xs"
    ></textarea>
    <div v-else class="grid gap-3 sm:grid-cols-2">
      <input
        v-model="apiToken"
        type="password"
        placeholder="API Token Penyedia Lama"
        class="min-h-[44px] rounded-lg border border-slate-300 bg-white px-3 font-mono text-sm"
      />
      <input
        v-if="source === 'keygen'"
        v-model="accountId"
        placeholder="Keygen Account ID"
        class="min-h-[44px] rounded-lg border border-slate-300 bg-white px-3 font-mono text-sm"
      />
    </div>

    <div class="flex flex-wrap items-center gap-4">
      <button
        @click="runImport"
        class="min-h-[44px] rounded-lg bg-amber-600 px-5 text-sm font-semibold text-white hover:bg-amber-700"
      >
        Impor Kunci Lama
      </button>
      <span role="status" aria-live="polite" class="text-xs text-slate-600">{{ status }}</span>
    </div>
  </div>
</template>
