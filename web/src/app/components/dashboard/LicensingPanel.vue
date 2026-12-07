<script setup lang="ts">
import { computed, ref, watch } from "vue";
import AppIcon from "../AppIcon.vue";
import { apiJson, copyText as copyStr, extractApiError } from "../../lib/api";

const props = defineProps<{
  appId: string;
  publicKey: string;
  licenses: any[];
  upstreams?: any[];
  proxyOnly?: boolean;
}>();

const emit = defineEmits<{
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const search = ref("");
const statusFilter = ref("all");
const selectedId = ref<string | null>(props.licenses[0]?.id ?? null);
const confirmRevoke = ref(false);
const revoking = ref(false);

const inlineEmail = ref("");
const inlineType = ref("node_locked");
const inlineSeats = ref(3);
const inlineExpiryDays = ref<number | undefined>(undefined);
const inlineDomain = ref("");
const showAdvancedIssue = ref(false);
const issuing = ref(false);

const activations = ref<any[]>([]);
const loadingActivations = ref(false);
const unlinkingActId = ref<string | null>(null);

const proxyEco = ref("npm");
const proxyUrl = ref("");
const proxyToken = ref("");
const proxyFeature = ref("");
const savingProxy = ref(false);
const deletingProxyId = ref<string | null>(null);

const appUpstreams = computed(() => (props.upstreams || []).filter((u) => u.appId === props.appId));

const proxyCommandPreview = computed(() => {
  const origin = typeof window !== "undefined" ? window.location.origin : "https://api.tertaut.com";
  const base = `${origin}/proxy/${proxyEco.value}/${props.appId}`;
  switch (proxyEco.value) {
    case "cargo":
      return `[registries.tertaut]\nindex = "sparse+${base}/"\n# Header: Authorization: Bearer TT-XXXX-YYYY-ZZZZ`;
    case "composer":
      return `composer config repositories.tertaut composer ${base}\ncomposer config bearer.tertaut TT-XXXX-YYYY-ZZZZ`;
    case "docker":
      return `docker login ${origin.replace(/^https?:\/\//, "")} -u license -p TT-XXXX-YYYY-ZZZZ\ndocker pull ${origin.replace(/^https?:\/\//, "")}/proxy/docker/${props.appId}/app:latest`;
    case "github":
      return `curl -H "Authorization: Bearer TT-XXXX-YYYY-ZZZZ" ${base}/releases/latest`;
    default:
      return `npm install @${props.appId}/pkg --registry=${base} --//${origin.replace(/^https?:\/\//, "")}/proxy/npm/${props.appId}/:_authToken=TT-XXXX-YYYY-ZZZZ`;
  }
});

watch(
  () => props.licenses,
  (list) => {
    if (!list.some((l) => l.id === selectedId.value)) {
      selectedId.value = list[0]?.id ?? null;
    }
    confirmRevoke.value = false;
  }
);

const filteredLicenses = computed(() => {
  const q = search.value.toLowerCase();
  return props.licenses.filter((l) => {
    const matchQ =
      l.licenseKey.toLowerCase().includes(q) || l.customerEmail.toLowerCase().includes(q);
    const matchF = statusFilter.value === "all" || l.status === statusFilter.value;
    return matchQ && matchF;
  });
});

const selectedLicense = computed(
  () =>
    filteredLicenses.value.find((l) => l.id === selectedId.value) ||
    filteredLicenses.value[0] ||
    null
);

watch(
  () => selectedLicense.value?.id,
  async (licId) => {
    if (!licId || props.proxyOnly) {
      activations.value = [];
      return;
    }
    await loadActivations(licId);
  },
  { immediate: true }
);

async function loadActivations(licId: string) {
  loadingActivations.value = true;
  try {
    const data = await apiJson<any>(`/v1/licenses/${encodeURIComponent(licId)}/activations`);
    activations.value = data.activations || [];
  } catch {
    activations.value = [];
  } finally {
    loadingActivations.value = false;
  }
}

const inspectorPayload = computed(() => {
  const lic = selectedLicense.value;
  if (!lic) return "";
  return JSON.stringify(
    {
      app_id: props.appId,
      license_key: lic.licenseKey,
      license_type: lic.licenseType,
      max_seats: lic.maxSeats,
      active_seats: lic.activeSeats ?? activations.value.length,
      status: lic.status,
      domain_binding: lic.domainBinding || null,
      public_key: props.publicKey || "ed25519_key",
      exp: lic.expiresAt || null,
    },
    null,
    2
  );
});

async function copyText(text: string, msg: string) {
  if (await copyStr(text)) {
    emit("toast", msg);
  }
}

async function issueInline() {
  issuing.value = true;
  try {
    const data = await apiJson<any>("/v1/licenses", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        customerEmail: inlineEmail.value.trim(),
        licenseType: inlineType.value,
        maxSeats: inlineSeats.value || 3,
        expiresInDays:
          inlineExpiryDays.value && inlineExpiryDays.value > 0 ? inlineExpiryDays.value : undefined,
        domainBinding: inlineDomain.value.trim() || undefined,
      }),
    });
    inlineEmail.value = "";
    inlineDomain.value = "";
    selectedId.value = data.id;
    emit("toast", `Lisensi ${data.licenseKey} diterbitkan`);
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menerbitkan"), "error");
  } finally {
    issuing.value = false;
  }
}

async function revokeSelected(id: string) {
  revoking.value = true;
  try {
    await apiJson(`/v1/licenses/${encodeURIComponent(id)}/revoke`, { method: "POST" });
    confirmRevoke.value = false;
    emit("toast", "Lisensi dicabut (REVOKED)");
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal mencabut lisensi"), "error");
  } finally {
    revoking.value = false;
  }
}

async function reactivateSelected(id: string) {
  revoking.value = true;
  try {
    await apiJson(`/v1/licenses/${encodeURIComponent(id)}`, {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ status: "ACTIVE" }),
    });
    emit("toast", "Lisensi diaktifkan kembali");
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal mengaktifkan kembali"), "error");
  } finally {
    revoking.value = false;
  }
}

async function unlinkActivation(licenseId: string, activationId: string) {
  unlinkingActId.value = activationId;
  try {
    await apiJson(
      `/v1/licenses/${encodeURIComponent(licenseId)}/activations/${encodeURIComponent(activationId)}`,
      { method: "DELETE" }
    );
    activations.value = activations.value.filter((a) => a.id !== activationId);
    emit("toast", "Perangkat dilepas dari lisensi");
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal melepas perangkat"), "error");
  } finally {
    unlinkingActId.value = null;
  }
}

async function saveProxyUpstream() {
  savingProxy.value = true;
  try {
    const data = await apiJson<any>("/v1/proxy-upstreams", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        ecosystem: proxyEco.value,
        upstreamUrl: proxyUrl.value,
        upstreamToken: proxyToken.value || undefined,
        requiredFeature: proxyFeature.value || undefined,
      }),
    });
    proxyUrl.value = "";
    proxyToken.value = "";
    emit("toast", `Proxy ${data.ecosystem} tersimpan`);
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menyimpan proxy"), "error");
  } finally {
    savingProxy.value = false;
  }
}

async function deleteUpstream(id: string) {
  deletingProxyId.value = id;
  try {
    await apiJson(`/v1/proxy-upstreams/${encodeURIComponent(id)}`, { method: "DELETE" });
    emit("toast", "Upstream proxy dihapus");
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menghapus upstream"), "error");
  } finally {
    deletingProxyId.value = null;
  }
}
</script>

<template>
  <!-- PACKAGE PROXY VIEW -->
  <div v-if="proxyOnly" class="grid gap-8 lg:grid-cols-2">
    <form @submit.prevent="saveProxyUpstream" class="brutal-card space-y-3 p-5">
      <div class="border-b border-zinc-900/15 pb-3">
        <h2 class="text-sm font-bold text-zinc-950">Package Registry Proxy</h2>
        <p class="mt-0.5 text-xs text-zinc-600">
          Endpoint: <code class="font-mono">/proxy/{{ proxyEco }}/{{ appId }}/*</code>
        </p>
      </div>
      <div class="grid gap-2 sm:grid-cols-2">
        <select v-model="proxyEco" class="brutal-input">
          <option value="npm">npm</option>
          <option value="cargo">Cargo</option>
          <option value="composer">Composer</option>
          <option value="docker">Docker OCI</option>
          <option value="github">GitHub Private Repo</option>
        </select>
        <input v-model="proxyFeature" placeholder="Feature flag (opsional)" class="brutal-input" />
      </div>
      <input
        v-model="proxyUrl"
        required
        type="url"
        placeholder="https://registry.example.com"
        class="brutal-input font-mono"
      />
      <div class="flex gap-2">
        <input
          v-model="proxyToken"
          type="password"
          placeholder="Upstream token (opsional)"
          class="brutal-input flex-1"
        />
        <button type="submit" :disabled="savingProxy" class="brutal-btn">
          {{ savingProxy ? "Menyimpan..." : "Simpan" }}
        </button>
      </div>

      <div
        v-if="appUpstreams.length"
        class="divide-y divide-zinc-900/15 border border-zinc-900/20 text-xs"
      >
        <div
          v-for="u in appUpstreams"
          :key="u.id"
          class="flex items-center justify-between gap-2 px-3 py-2"
        >
          <div class="min-w-0">
            <span class="font-mono font-bold uppercase text-zinc-950">{{ u.ecosystem }}</span>
            <p class="truncate font-mono text-[11px] text-zinc-500">{{ u.upstreamUrl }}</p>
          </div>
          <button
            type="button"
            :disabled="deletingProxyId === u.id"
            @click="deleteUpstream(u.id)"
            class="text-xs font-semibold text-rose-600 hover:underline"
          >
            Hapus
          </button>
        </div>
      </div>
    </form>

    <div class="space-y-3">
      <div class="flex items-center justify-between border-b border-zinc-900/15 pb-2">
        <div>
          <h2 class="text-sm font-bold text-zinc-950">Panduan Konfigurasi Klien</h2>
          <p class="mt-0.5 text-xs text-zinc-600">
            Gunakan license key pada header Authorization: Bearer.
          </p>
        </div>
        <button
          type="button"
          @click="copyText(proxyCommandPreview, 'Command proxy disalin')"
          class="brutal-btn-secondary min-h-[36px] px-3 py-1"
        >
          Salin Command
        </button>
      </div>
      <div class="overflow-hidden border-2 border-zinc-950 bg-zinc-950 shadow-[3px_3px_0_#09090b]">
        <div class="border-b border-zinc-800 px-3 py-1.5 font-mono text-[10px] text-zinc-400">
          {{ proxyEco }} · /proxy/{{ proxyEco }}/{{ appId }}
        </div>
        <pre class="min-h-[110px] overflow-x-auto p-3.5 font-mono text-xs text-emerald-400">{{
          proxyCommandPreview
        }}</pre>
      </div>
    </div>
  </div>

  <!-- SPLIT-PANE LICENSING VIEW -->
  <div v-else class="space-y-5">
    <form @submit.prevent="issueInline" class="brutal-panel space-y-3 p-4">
      <div class="flex flex-col items-stretch gap-2 sm:flex-row sm:items-center">
        <input
          v-model="inlineEmail"
          type="email"
          required
          placeholder="Ketik email pembeli + Enter untuk langsung terbit..."
          class="brutal-input flex-1"
        />
        <select v-model="inlineType" class="brutal-input font-mono sm:w-44">
          <option value="node_locked">node_locked</option>
          <option value="floating">floating</option>
          <option value="perpetual_fallback">perpetual_fallback</option>
          <option value="domain_bound">domain_bound</option>
          <option value="hardware_feature">hardware_feature</option>
        </select>
        <button
          type="button"
          @click="showAdvancedIssue = !showAdvancedIssue"
          class="brutal-btn-secondary shrink-0"
        >
          {{ showAdvancedIssue ? "Ringkas" : "Opsi Lanjut" }}
        </button>
        <button type="submit" :disabled="issuing" class="brutal-btn shrink-0">
          <AppIcon name="plus" :size="14" />
          <span>{{ issuing ? "Menerbitkan..." : "Terbitkan" }}</span>
        </button>
      </div>

      <div
        v-if="showAdvancedIssue"
        class="grid gap-3 border-t border-zinc-900/15 pt-3 sm:grid-cols-3 text-xs"
      >
        <div>
          <label for="iss-seats" class="mb-1 block font-semibold text-zinc-700">Max Seats</label>
          <input
            id="iss-seats"
            v-model.number="inlineSeats"
            type="number"
            min="1"
            class="brutal-input"
          />
        </div>
        <div>
          <label for="iss-exp" class="mb-1 block font-semibold text-zinc-700"
            >Kadaluwarsa (Hari, opsional)</label
          >
          <input
            id="iss-exp"
            v-model.number="inlineExpiryDays"
            type="number"
            min="1"
            placeholder="Perpetual jika kosong"
            class="brutal-input"
          />
        </div>
        <div>
          <label for="iss-dom" class="mb-1 block font-semibold text-zinc-700"
            >Domain Binding (opsional)</label
          >
          <input
            id="iss-dom"
            v-model="inlineDomain"
            placeholder="app.klien.com"
            class="brutal-input font-mono"
          />
        </div>
      </div>
    </form>

    <div class="grid grid-cols-1 gap-6 lg:grid-cols-12">
      <!-- Left: Filter + Compact Table -->
      <div class="space-y-3 lg:col-span-7 lg:border-r lg:border-zinc-900/15 lg:pr-6">
        <div class="flex items-center gap-2">
          <div class="relative flex-1">
            <AppIcon
              name="search"
              :size="14"
              class="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-zinc-400"
            />
            <input
              v-model="search"
              type="text"
              placeholder="Filter kunci atau email..."
              class="brutal-input pl-8"
            />
          </div>
          <select v-model="statusFilter" class="brutal-input w-32">
            <option value="all">Semua</option>
            <option value="ACTIVE">ACTIVE</option>
            <option value="REVOKED">REVOKED</option>
          </select>
        </div>

        <div class="overflow-x-auto border-2 border-zinc-950 bg-white">
          <table class="w-full border-collapse text-left">
            <thead>
              <tr
                class="border-b border-zinc-900/15 bg-zinc-50 font-mono text-[11px] font-bold uppercase tracking-wider text-zinc-500"
              >
                <th class="px-2.5 py-2.5">Kunci</th>
                <th class="px-2.5 py-2.5">Pelanggan</th>
                <th class="px-2.5 py-2.5">Model</th>
                <th class="px-2.5 py-2.5 text-right">Status</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-zinc-900/15 text-xs">
              <tr v-if="filteredLicenses.length === 0">
                <td colspan="4" class="py-8 text-center text-xs text-zinc-500">
                  Belum ada lisensi yang cocok.
                </td>
              </tr>
              <tr
                v-for="l in filteredLicenses"
                :key="l.id"
                tabindex="0"
                role="button"
                @click="
                  selectedId = l.id;
                  confirmRevoke = false;
                "
                @keydown.enter.prevent="
                  selectedId = l.id;
                  confirmRevoke = false;
                "
                :class="selectedLicense?.id === l.id ? 'bg-amber-50' : 'hover:bg-zinc-50'"
                class="cursor-pointer transition-colors focus:bg-amber-50 focus:outline-none"
              >
                <td class="px-2.5 py-2.5">
                  <div class="inline-flex items-center gap-1.5">
                    <span class="font-mono font-semibold text-zinc-950">{{ l.licenseKey }}</span>
                    <button
                      type="button"
                      @click.stop="copyText(l.licenseKey, `Kunci ${l.licenseKey} disalin`)"
                      class="p-1 text-zinc-400 hover:text-zinc-950"
                      title="Salin kunci"
                    >
                      <AppIcon name="copy" :size="12" />
                    </button>
                  </div>
                </td>
                <td class="max-w-[140px] truncate px-2.5 py-2.5 text-zinc-700">
                  {{ l.customerEmail }}
                </td>
                <td class="px-2.5 py-2.5 font-mono text-zinc-600">{{ l.licenseType }}</td>
                <td class="px-2.5 py-2.5 text-right">
                  <span
                    class="border px-1.5 py-0.5 font-mono text-[10px] font-bold"
                    :class="
                      l.status === 'ACTIVE'
                        ? 'border-zinc-950 bg-emerald-200 text-zinc-950'
                        : 'border-zinc-950 bg-rose-200 text-rose-950'
                    "
                  >
                    {{ l.status }}
                  </span>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <!-- Right: Split Inspector -->
      <div class="space-y-5 lg:col-span-5">
        <div
          v-if="!selectedLicense"
          class="brutal-card border-dashed py-10 text-center text-xs text-zinc-500"
        >
          Pilih lisensi di kiri atau terbitkan lisensi baru.
        </div>
        <template v-else>
          <div class="brutal-card p-4 space-y-4">
            <div class="flex items-start justify-between gap-2 border-b border-zinc-900/15 pb-3">
              <div>
                <div class="font-mono text-sm font-bold text-zinc-950">
                  {{ selectedLicense.licenseKey }}
                </div>
                <div class="text-xs text-zinc-600">
                  {{ selectedLicense.customerEmail }} · {{ activations.length }}/{{
                    selectedLicense.maxSeats
                  }}
                  seats
                </div>
              </div>
              <template v-if="selectedLicense.status === 'ACTIVE'">
                <div v-if="confirmRevoke" class="flex items-center gap-1.5">
                  <button
                    @click="revokeSelected(selectedLicense.id)"
                    :disabled="revoking"
                    class="min-h-[36px] border-2 border-zinc-950 bg-rose-600 px-2.5 text-xs font-bold text-white"
                  >
                    Yakin Revoke
                  </button>
                  <button
                    @click="confirmRevoke = false"
                    class="brutal-btn-secondary min-h-[36px] px-2.5 py-1"
                  >
                    Batal
                  </button>
                </div>
                <button
                  v-else
                  @click="confirmRevoke = true"
                  class="min-h-[36px] border border-rose-600 bg-white px-2.5 text-xs font-semibold text-rose-700 hover:bg-rose-50"
                >
                  Revoke
                </button>
              </template>
              <button
                v-else
                @click="reactivateSelected(selectedLicense.id)"
                :disabled="revoking"
                class="brutal-btn-secondary min-h-[36px] px-2.5 py-1"
              >
                Aktifkan Lagi
              </button>
            </div>

            <!-- Bound Devices (HWID Activations) -->
            <div class="space-y-2">
              <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-zinc-500">
                Perangkat Terikat (HWID)
              </div>
              <div v-if="loadingActivations" class="text-xs text-zinc-500">Memuat aktivasi...</div>
              <div v-else-if="activations.length === 0" class="text-xs text-zinc-500">
                Belum ada perangkat terikat.
              </div>
              <div
                v-for="act in activations"
                :key="act.id"
                class="flex items-center justify-between gap-2 border border-zinc-900/20 bg-zinc-50 px-2.5 py-2 text-xs"
              >
                <div class="min-w-0">
                  <div class="truncate font-semibold text-zinc-900">
                    {{ act.deviceName || "Perangkat" }}
                  </div>
                  <div class="truncate font-mono text-[11px] text-zinc-500">{{ act.hwidHash }}</div>
                </div>
                <button
                  type="button"
                  :disabled="unlinkingActId === act.id"
                  @click="unlinkActivation(selectedLicense.id, act.id)"
                  class="shrink-0 text-xs font-semibold text-rose-600 hover:underline"
                >
                  Lepas
                </button>
              </div>
            </div>
          </div>

          <div class="space-y-1.5">
            <div class="flex items-center justify-between">
              <span class="font-mono text-[11px] font-bold uppercase tracking-wider text-zinc-500"
                >Ringkasan Metadata Lisensi</span
              >
              <button
                @click="copyText(inspectorPayload, 'Metadata JSON disalin')"
                class="text-xs font-semibold text-zinc-700 hover:text-zinc-950"
              >
                Salin JSON
              </button>
            </div>
            <div class="overflow-hidden border-2 border-zinc-950 bg-zinc-950">
              <div class="border-b border-zinc-800 px-3 py-1 font-mono text-[10px] text-zinc-400">
                json · license_metadata
              </div>
              <pre class="overflow-x-auto p-3 font-mono text-[11px] text-emerald-400">{{
                inspectorPayload
              }}</pre>
            </div>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>
