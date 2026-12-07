<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError } from "../../lib/api";

const props = defineProps<{ appId: string }>();
const emit = defineEmits<{
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const mode = ref<"json" | "api">("json");
const source = ref<"lemon_squeezy" | "polar" | "keygen">("lemon_squeezy");
const migrationInput = ref("");
const apiToken = ref("");
const accountId = ref("");
const status = ref("");
const importing = ref(false);

function parseRecords(raw: string): any[] {
  const trimmed = raw.trim();
  if (!trimmed) {
    throw new Error("Tempel data JSON array atau CSV terlebih dahulu.");
  }
  if (trimmed.startsWith("[") || trimmed.startsWith("{")) {
    const parsed = JSON.parse(trimmed);
    return Array.isArray(parsed) ? parsed : [parsed];
  }
  // CSV: licenseKey,customerEmail,maxSeats,status
  const lines = trimmed
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter(Boolean);
  if (lines.length === 0) throw new Error("Data CSV kosong.");

  const firstCols = lines[0].split(",").map((c) => c.trim().toLowerCase());
  const startIdx = firstCols[0]?.includes("key") || firstCols[1]?.includes("email") ? 1 : 0;

  const records = [];
  for (let i = startIdx; i < lines.length; i++) {
    const cols = lines[i].split(",").map((c) => c.trim().replace(/^"|"$/g, ""));
    if (!cols[0] || !cols[1]) continue;
    records.push({
      licenseKey: cols[0],
      customerEmail: cols[1],
      maxSeats: cols[2] ? parseInt(cols[2], 10) || 3 : 3,
      status: cols[3] || "ACTIVE",
    });
  }
  if (records.length === 0) {
    throw new Error("Tidak ada baris valid (format CSV: licenseKey,customerEmail,maxSeats).");
  }
  return records;
}

async function runImport() {
  importing.value = true;
  status.value = "Mengimpor...";
  try {
    const endpoint = mode.value === "json" ? "/v1/migrator/import" : "/v1/migrator/pull";
    const body =
      mode.value === "json"
        ? { appId: props.appId, source: source.value, records: parseRecords(migrationInput.value) }
        : {
            appId: props.appId,
            source: source.value,
            apiToken: apiToken.value.trim(),
            accountId: accountId.value.trim() || undefined,
          };

    const data = await apiJson<any>(endpoint, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(body),
    });
    const msg = `Berhasil impor ${data.imported} kunci (dilewati: ${data.skippedExisting}).`;
    status.value = msg;
    emit("toast", msg);
    emit("refresh");
  } catch (e: any) {
    const msg = extractApiError(e?.message, "Gagal impor");
    status.value = msg;
    emit("toast", msg, "error");
  } finally {
    importing.value = false;
  }
}
</script>

<template>
  <div class="brutal-card max-w-3xl space-y-5 p-6">
    <div class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-900/15 pb-4">
      <div>
        <h2 class="text-sm font-bold text-zinc-950">1-Click Migrator (Tanpa Ganti Kunci)</h2>
        <p class="mt-0.5 text-xs text-zinc-600">
          Pertahankan seluruh string kunci lama agar pelanggan tidak perlu re-registrasi.
        </p>
      </div>
      <div class="flex gap-2 text-xs">
        <button
          type="button"
          @click="mode = 'json'"
          :class="mode === 'json' ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
        >
          JSON / CSV
        </button>
        <button
          type="button"
          @click="mode = 'api'"
          :class="mode === 'api' ? 'brutal-btn-amber' : 'brutal-btn-secondary'"
        >
          Tarik via API
        </button>
      </div>
    </div>

    <div>
      <label for="mig-src" class="mb-1 block text-xs font-semibold text-zinc-800">
        Penyedia Sumber
      </label>
      <select id="mig-src" v-model="source" class="brutal-input min-h-[44px] sm:w-64">
        <option value="lemon_squeezy">Lemon Squeezy</option>
        <option value="polar">Polar.sh</option>
        <option value="keygen">Keygen</option>
      </select>
    </div>

    <div v-if="mode === 'json'">
      <label for="mig-data" class="mb-1 block text-xs font-semibold text-zinc-800">
        Data JSON Array atau CSV (<code>licenseKey,customerEmail,maxSeats</code>)
      </label>
      <textarea
        id="mig-data"
        v-model="migrationInput"
        rows="6"
        placeholder='[{"licenseKey": "LS-OLD-1111-2222", "customerEmail": "user@domain.com", "maxSeats": 3}]&#10;atau CSV:&#10;LS-OLD-1111-2222,user@domain.com,3'
        class="brutal-input font-mono text-xs"
      ></textarea>
    </div>
    <div v-else class="grid gap-3 sm:grid-cols-2">
      <div>
        <label for="mig-token" class="mb-1 block text-xs font-semibold text-zinc-800">
          API Token Penyedia Lama
        </label>
        <input
          id="mig-token"
          v-model="apiToken"
          type="password"
          placeholder="API Token"
          class="brutal-input min-h-[44px] font-mono"
        />
      </div>
      <div v-if="source === 'keygen'">
        <label for="mig-acc" class="mb-1 block text-xs font-semibold text-zinc-800">
          Keygen Account ID
        </label>
        <input
          id="mig-acc"
          v-model="accountId"
          placeholder="Keygen Account ID"
          class="brutal-input min-h-[44px] font-mono"
        />
      </div>
    </div>

    <div class="flex flex-wrap items-center gap-4">
      <button
        type="button"
        @click="runImport"
        :disabled="importing"
        class="brutal-btn min-h-[44px]"
      >
        {{ importing ? "Mengimpor..." : "Impor Kunci Lama" }}
      </button>
      <span role="status" aria-live="polite" class="text-xs text-zinc-700">{{ status }}</span>
    </div>
  </div>
</template>
