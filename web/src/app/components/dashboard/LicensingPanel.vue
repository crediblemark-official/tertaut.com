<script setup lang="ts">
import { computed, ref, watch } from "vue";
import AppIcon from "../AppIcon.vue";

const props = defineProps<{
  appId: string;
  publicKey: string;
  licenses: any[];
  upstreams?: any[];
  proxyOnly?: boolean;
}>();

const emit = defineEmits<{
  refresh: [];
  toast: [msg: string];
}>();

const search = ref("");
const statusFilter = ref("all");
const selectedId = ref<string | null>(props.licenses[0]?.id ?? null);
const confirmRevoke = ref(false);

const inlineEmail = ref("");
const inlineType = ref("node_locked");
const issuing = ref(false);

const proxyEco = ref("npm");
const proxyUrl = ref("");
const proxyToken = ref("");
const proxyFeature = ref("");
const proxyTestOut = ref("$ siap menguji akses registry...");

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

const inspectorPayload = computed(() => {
  const lic = selectedLicense.value;
  if (!lic) return "";
  return JSON.stringify(
    {
      app_id: props.appId,
      license_key: lic.licenseKey,
      license_type: lic.licenseType,
      max_seats: lic.maxSeats,
      status: lic.status,
      public_key: props.publicKey || "ed25519_key",
      exp: lic.expiresAt || null,
    },
    null,
    2
  );
});

function copyText(text: string, msg: string) {
  navigator.clipboard.writeText(text);
  emit("toast", msg);
}

async function issueInline() {
  issuing.value = true;
  try {
    const res = await fetch("/v1/licenses", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        customerEmail: inlineEmail.value.trim(),
        licenseType: inlineType.value,
        maxSeats: 3,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal menerbitkan");
    inlineEmail.value = "";
    selectedId.value = data.id;
    emit("toast", `Lisensi ${data.licenseKey} diterbitkan`);
    emit("refresh");
  } catch (e: any) {
    emit("toast", e.message);
  } finally {
    issuing.value = false;
  }
}

async function revokeSelected(id: string) {
  const res = await fetch(`/v1/licenses/${encodeURIComponent(id)}/revoke`, { method: "POST" });
  if (res.ok) {
    confirmRevoke.value = false;
    emit("toast", "Lisensi dicabut (REVOKED)");
    emit("refresh");
  }
}

async function saveProxyUpstream() {
  const res = await fetch("/v1/proxy-upstreams", {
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
  const data = await res.json();
  if (res.ok) {
    proxyUrl.value = "";
    proxyToken.value = "";
    proxyTestOut.value = `$ npm install @${props.appId}/pkg --registry=https://tertaut.com/proxy/${data.ecosystem}/${props.appId}\n> Upstream tersimpan & siap verifikasi Ed25519.`;
    emit("toast", `Proxy ${data.ecosystem} tersimpan`);
    emit("refresh");
  } else {
    emit("toast", data?.error?.message || "Gagal menyimpan proxy");
  }
}
</script>

<template>
  <!-- PACKAGE PROXY VIEW -->
  <div v-if="proxyOnly" class="grid gap-8 lg:grid-cols-2">
    <form @submit.prevent="saveProxyUpstream" class="space-y-3">
      <div class="border-b border-zinc-200 pb-2">
        <h2 class="text-sm font-semibold text-zinc-950">Package Registry Proxy</h2>
        <p class="mt-0.5 text-xs text-zinc-500">
          Endpoint: <code class="font-mono">/proxy/{{ proxyEco }}/{{ appId }}/*</code>
        </p>
      </div>
      <div class="grid gap-2 sm:grid-cols-2">
        <select
          v-model="proxyEco"
          class="rounded border border-zinc-200 bg-white px-3 py-1.5 text-xs"
        >
          <option value="npm">npm</option>
          <option value="cargo">Cargo</option>
          <option value="composer">Composer</option>
          <option value="docker">Docker OCI</option>
          <option value="github">GitHub Private Repo</option>
        </select>
        <input
          v-model="proxyFeature"
          placeholder="Feature flag (opsional)"
          class="rounded border border-zinc-200 px-3 py-1.5 text-xs"
        />
      </div>
      <input
        v-model="proxyUrl"
        required
        placeholder="https://registry.example.com"
        class="w-full rounded border border-zinc-200 px-3 py-1.5 font-mono text-xs"
      />
      <div class="flex gap-2">
        <input
          v-model="proxyToken"
          type="password"
          placeholder="Upstream token (opsional)"
          class="flex-1 rounded border border-zinc-200 px-3 py-1.5 text-xs"
        />
        <button
          type="submit"
          class="rounded bg-zinc-950 px-3.5 py-1.5 text-xs font-medium text-white hover:bg-zinc-800"
        >
          Simpan
        </button>
      </div>
      <p v-if="upstreams?.length" class="font-mono text-[11px] text-zinc-500">
        Terpasang: {{ upstreams.map((u) => `${u.ecosystem} (${u.appId})`).join(", ") }}
      </p>
    </form>

    <div class="space-y-3">
      <div class="border-b border-zinc-200 pb-2">
        <h2 class="text-sm font-semibold text-zinc-950">Terminal Uji Pull</h2>
        <p class="mt-0.5 text-xs text-zinc-500">
          Gunakan license key pada header Authorization: Bearer.
        </p>
      </div>
      <div class="overflow-hidden rounded border border-zinc-800 bg-zinc-950">
        <div class="border-b border-zinc-800 px-3 py-1.5 font-mono text-[10px] text-zinc-400">
          bash · /proxy/{{ proxyEco }}/{{ appId }}
        </div>
        <pre class="min-h-[96px] overflow-x-auto p-3.5 font-mono text-xs text-emerald-400">{{
          proxyTestOut
        }}</pre>
      </div>
    </div>
  </div>

  <!-- SPLIT-PANE LICENSING VIEW -->
  <div v-else class="space-y-5">
    <form
      @submit.prevent="issueInline"
      class="flex flex-col items-stretch gap-2 border-b border-zinc-200 pb-4 sm:flex-row sm:items-center"
    >
      <input
        v-model="inlineEmail"
        type="email"
        required
        placeholder="Ketik email pembeli + Enter untuk langsung terbit..."
        class="flex-1 rounded border border-zinc-200 px-3 py-1.5 text-xs focus:border-zinc-950 focus:outline-none sm:text-sm"
      />
      <select
        v-model="inlineType"
        class="rounded border border-zinc-200 bg-white px-2.5 py-1.5 font-mono text-xs text-zinc-700 focus:border-zinc-950 focus:outline-none sm:text-sm"
      >
        <option value="node_locked">node_locked</option>
        <option value="floating">floating</option>
        <option value="perpetual_fallback">perpetual_fallback</option>
        <option value="domain_bound">domain_bound</option>
        <option value="hardware_feature">hardware_feature</option>
      </select>
      <button
        type="submit"
        :disabled="issuing"
        class="inline-flex shrink-0 items-center justify-center gap-1.5 rounded bg-zinc-950 px-3.5 py-1.5 text-xs font-medium text-white transition-colors hover:bg-zinc-800 sm:text-sm"
      >
        <AppIcon name="plus" :size="14" />
        <span>{{ issuing ? "Menerbitkan..." : "Terbitkan" }}</span>
      </button>
    </form>

    <div class="grid grid-cols-1 gap-6 lg:grid-cols-12">
      <!-- Left: Filter + Compact Table -->
      <div class="space-y-3 lg:col-span-7 lg:border-r lg:border-zinc-200 lg:pr-6">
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
              class="w-full rounded border border-zinc-200 bg-white py-1.5 pl-8 pr-3 text-xs focus:border-zinc-950 focus:outline-none"
            />
          </div>
          <select
            v-model="statusFilter"
            class="rounded border border-zinc-200 bg-white px-2.5 py-1.5 text-xs text-zinc-700 focus:border-zinc-950 focus:outline-none"
          >
            <option value="all">Semua</option>
            <option value="ACTIVE">ACTIVE</option>
            <option value="REVOKED">REVOKED</option>
          </select>
        </div>

        <div class="overflow-x-auto border-y border-zinc-200">
          <table class="w-full border-collapse text-left">
            <thead>
              <tr
                class="border-b border-zinc-200 text-[11px] font-medium uppercase tracking-wider text-zinc-400"
              >
                <th class="px-2 py-2">Kunci</th>
                <th class="px-2 py-2">Pelanggan</th>
                <th class="px-2 py-2">Model</th>
                <th class="px-2 py-2 text-right">Status</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-zinc-200/80 text-xs">
              <tr v-if="filteredLicenses.length === 0">
                <td colspan="4" class="py-8 text-center text-xs text-zinc-400">
                  Belum ada lisensi yang cocok.
                </td>
              </tr>
              <tr
                v-for="l in filteredLicenses"
                :key="l.id"
                @click="
                  selectedId = l.id;
                  confirmRevoke = false;
                "
                :class="selectedLicense?.id === l.id ? 'bg-zinc-100/90' : 'hover:bg-zinc-50'"
                class="cursor-pointer transition-colors"
              >
                <td class="px-2 py-2.5">
                  <div class="inline-flex items-center gap-1.5">
                    <span class="font-mono font-medium text-zinc-950">{{ l.licenseKey }}</span>
                    <button
                      type="button"
                      @click.stop="copyText(l.licenseKey, `Kunci ${l.licenseKey} disalin`)"
                      class="rounded p-0.5 text-zinc-400 hover:text-zinc-950"
                      title="Salin kunci"
                    >
                      <AppIcon name="copy" :size="12" />
                    </button>
                  </div>
                </td>
                <td class="max-w-[140px] truncate px-2 py-2.5 text-zinc-600">
                  {{ l.customerEmail }}
                </td>
                <td class="px-2 py-2.5 font-mono text-zinc-500">{{ l.licenseType }}</td>
                <td class="px-2 py-2.5 text-right">
                  <span
                    class="inline-flex items-center gap-1.5 font-mono text-[11px]"
                    :class="l.status === 'ACTIVE' ? 'text-emerald-700' : 'text-rose-600'"
                  >
                    <span
                      class="h-1.5 w-1.5 rounded-full"
                      :class="l.status === 'ACTIVE' ? 'bg-emerald-500' : 'bg-rose-500'"
                    ></span>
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
          class="rounded border border-dashed border-zinc-200 py-10 text-center text-xs text-zinc-400"
        >
          Pilih lisensi di kiri atau terbitkan lisensi baru.
        </div>
        <template v-else>
          <div class="flex items-center justify-between border-b border-zinc-200 pb-3">
            <div>
              <div class="font-mono text-sm font-semibold text-zinc-950">
                {{ selectedLicense.licenseKey }}
              </div>
              <div class="text-xs text-zinc-500">
                {{ selectedLicense.customerEmail }} · {{ selectedLicense.maxSeats }} seats
              </div>
            </div>
            <template v-if="selectedLicense.status === 'ACTIVE'">
              <div v-if="confirmRevoke" class="flex items-center gap-1.5">
                <button
                  @click="revokeSelected(selectedLicense.id)"
                  class="rounded bg-rose-600 px-2.5 py-1 text-xs font-medium text-white"
                >
                  Yakin Revoke
                </button>
                <button
                  @click="confirmRevoke = false"
                  class="rounded border border-zinc-200 px-2 py-1 text-xs text-zinc-600"
                >
                  Batal
                </button>
              </div>
              <button
                v-else
                @click="confirmRevoke = true"
                class="rounded border border-zinc-200 px-2.5 py-1 text-xs font-medium text-rose-600 hover:border-rose-300"
              >
                Revoke
              </button>
            </template>
          </div>

          <div class="space-y-1.5">
            <div class="flex items-center justify-between">
              <span class="text-[11px] font-medium uppercase tracking-wider text-zinc-400"
                >Ed25519 Offline Lease Preview</span
              >
              <button
                @click="copyText(inspectorPayload, 'Payload JSON disalin')"
                class="text-xs font-medium text-zinc-600 hover:text-zinc-950"
              >
                Salin JSON
              </button>
            </div>
            <div class="overflow-hidden rounded border border-zinc-800 bg-zinc-950">
              <div class="border-b border-zinc-800 px-3 py-1 font-mono text-[10px] text-zinc-400">
                json · signed_lease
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
