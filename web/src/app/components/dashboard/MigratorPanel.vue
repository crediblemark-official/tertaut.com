<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import AppButton from "../common/AppButton.vue";
import AppInput from "../common/AppInput.vue";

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
  if (!trimmed) throw new Error("Tempel data JSON array atau CSV terlebih dahulu.");
  if (trimmed.startsWith("[") || trimmed.startsWith("{")) {
    const parsed = JSON.parse(trimmed);
    return Array.isArray(parsed) ? parsed : [parsed];
  }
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
  <div class="divide-y-2 divide-slate-950 bg-surface">
    <div class="flex flex-wrap items-center justify-between gap-3 px-4 py-4 lg:px-6">
      <div>
        <h2 class="text-sm font-bold text-slate-950">1-Click Migrator (Tanpa Ganti Kunci)</h2>
        <p class="mt-0.5 text-xs text-slate-600">
          Pertahankan string kunci lama agar pelanggan tidak perlu re-registrasi.
        </p>
      </div>
      <div class="flex gap-2">
        <AppButton
          :variant="mode === 'json' ? 'accent' : 'secondary'"
          size="sm"
          @click="mode = 'json'"
        >
          JSON / CSV
        </AppButton>
        <AppButton
          :variant="mode === 'api' ? 'accent' : 'secondary'"
          size="sm"
          @click="mode = 'api'"
        >
          Tarik via API
        </AppButton>
      </div>
    </div>

    <div class="space-y-4 px-4 py-5 lg:px-6">
      <div class="space-y-1.5 sm:w-72">
        <label for="mig-src" class="block text-xs font-semibold text-slate-700"
          >Penyedia Sumber</label
        >
        <select
          id="mig-src"
          v-model="source"
          class="min-h-[44px] w-full rounded-none border border-[1.5px] border-slate-950 bg-surface px-3 text-sm text-slate-950 focus:border-amber-600 focus:outline-none"
        >
          <option value="lemon_squeezy">Lemon Squeezy</option>
          <option value="polar">Polar.sh</option>
          <option value="keygen">Keygen</option>
        </select>
      </div>

      <div v-if="mode === 'json'" class="space-y-1.5">
        <label for="mig-data" class="block text-xs font-semibold text-slate-700">
          Data JSON Array atau CSV (<code class="font-mono">licenseKey,customerEmail,maxSeats</code
          >)
        </label>
        <textarea
          id="mig-data"
          v-model="migrationInput"
          rows="6"
          placeholder='[{"licenseKey": "LS-OLD-1111-2222", "customerEmail": "user@domain.com", "maxSeats": 3}]'
          class="w-full rounded-none border border-[1.5px] border-slate-950 bg-surface p-3 font-mono text-xs text-slate-950 focus:border-amber-600 focus:outline-none"
        ></textarea>
      </div>
      <div v-else class="grid gap-3 sm:grid-cols-2">
        <AppInput
          id="mig-token"
          v-model="apiToken"
          type="password"
          label="API Token"
          placeholder="API Token"
          mono
        />
        <AppInput
          v-if="source === 'keygen'"
          id="mig-acc"
          v-model="accountId"
          label="Keygen Account ID"
          placeholder="Keygen Account ID"
          mono
        />
      </div>

      <div class="flex flex-wrap items-center gap-4">
        <AppButton :loading="importing" @click="runImport">Impor</AppButton>
        <span role="status" aria-live="polite" class="text-xs text-slate-700">{{ status }}</span>
      </div>
    </div>
  </div>
</template>
