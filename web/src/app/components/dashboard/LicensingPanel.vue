<script setup lang="ts">
import { ref } from "vue";

const props = defineProps<{
  appId: string;
  licenses: any[];
  upstreams: any[];
}>();

const emit = defineEmits<{
  refresh: [];
  "update:appId": [value: string];
}>();

const publicKey = ref("");
const newProdName = ref("");
const newProdSlug = ref("");
const newProdType = ref("desktop_onprem");
const prodStatus = ref("");

const issueEmail = ref("");
const issueType = ref("node_locked");
const issueSeats = ref(3);
const issueStatus = ref("");

const proxyEco = ref("npm");
const proxyUrl = ref("");
const proxyToken = ref("");
const proxyFeature = ref("");
const proxyStatus = ref("");

async function createProduct() {
  prodStatus.value = "Menyimpan...";
  try {
    const res = await fetch("/v1/products", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        builderId: "00000000-0000-0000-0000-000000000000",
        name: newProdName.value,
        slug: newProdSlug.value,
        appType: newProdType.value,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal membuat produk");
    emit("update:appId", data.id);
    publicKey.value = data.publicKeyB64;
    prodStatus.value = `Dibuat: ${data.id}`;
    newProdName.value = "";
    newProdSlug.value = "";
    emit("refresh");
  } catch (e: any) {
    prodStatus.value = e.message;
  }
}

async function loadPublicKey() {
  const res = await fetch(`/v1/products/${encodeURIComponent(props.appId)}/public-key`);
  if (res.ok) {
    publicKey.value = (await res.json()).publicKeyB64;
  }
}

async function issueLicense() {
  issueStatus.value = "Menerbitkan...";
  try {
    const res = await fetch("/v1/licenses", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        customerEmail: issueEmail.value,
        licenseType: issueType.value,
        maxSeats: issueSeats.value,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal menerbitkan lisensi");
    issueStatus.value = `Terbit: ${data.licenseKey}`;
    issueEmail.value = "";
    emit("refresh");
  } catch (e: any) {
    issueStatus.value = e.message;
  }
}

async function revokeLicense(id: string) {
  const res = await fetch(`/v1/licenses/${encodeURIComponent(id)}/revoke`, { method: "POST" });
  if (res.ok) emit("refresh");
}

async function saveProxyUpstream() {
  proxyStatus.value = "Menyimpan...";
  try {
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
    if (!res.ok) throw new Error(data?.error?.message || "Gagal menyimpan upstream");
    proxyStatus.value = `Tersimpan (${data.ecosystem})`;
    proxyUrl.value = "";
    proxyToken.value = "";
    emit("refresh");
  } catch (e: any) {
    proxyStatus.value = e.message;
  }
}
</script>

<template>
  <div class="space-y-6">
    <div class="grid gap-6 md:grid-cols-2">
      <form
        @submit.prevent="createProduct"
        class="rounded-xl border border-slate-200 bg-white p-6 space-y-3"
      >
        <h2 class="text-base font-semibold text-slate-900">Buat Produk Baru</h2>
        <div class="grid gap-2 sm:grid-cols-2">
          <input
            v-model="newProdName"
            required
            placeholder="Nama Produk"
            class="rounded-lg border border-slate-300 px-3 py-2 text-xs"
          />
          <input
            v-model="newProdSlug"
            required
            placeholder="slug-produk"
            class="rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs"
          />
        </div>
        <div class="flex items-center gap-3">
          <select
            v-model="newProdType"
            class="rounded-lg border border-slate-300 px-3 py-2 text-xs"
          >
            <option value="desktop_onprem">Desktop / Plugin / AI Lokal</option>
            <option value="saas_web">Web / SaaS / Self-Hosted</option>
          </select>
          <button
            type="submit"
            class="rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white"
          >
            Buat
          </button>
          <span class="font-mono text-xs text-slate-600">{{ prodStatus }}</span>
        </div>
      </form>

      <div class="rounded-xl border border-slate-200 bg-white p-6 space-y-3">
        <h2 class="text-base font-semibold text-slate-900">Ed25519 Offline Public Key</h2>
        <p class="text-xs text-slate-500">
          Embed public key ke SDK untuk verifikasi offline &lt;1 ms.
        </p>
        <button
          @click="loadPublicKey"
          class="rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white"
        >
          Ambil Key ({{ appId }})
        </button>
        <p
          v-if="publicKey"
          class="break-all rounded-lg bg-slate-950 p-3 font-mono text-xs text-amber-300"
        >
          {{ publicKey }}
        </p>
      </div>
    </div>

    <div class="grid gap-6 md:grid-cols-2">
      <form
        @submit.prevent="issueLicense"
        class="rounded-xl border border-slate-200 bg-white p-6 space-y-3"
      >
        <h2 class="text-base font-semibold text-slate-900">Terbitkan Lisensi Baru</h2>
        <div class="grid gap-2 sm:grid-cols-2">
          <input
            v-model="issueEmail"
            type="email"
            required
            placeholder="customer@email.com"
            class="rounded-lg border border-slate-300 px-3 py-2 text-xs"
          />
          <select v-model="issueType" class="rounded-lg border border-slate-300 px-3 py-2 text-xs">
            <option value="node_locked">Node-Locked</option>
            <option value="floating">Floating Lease</option>
            <option value="perpetual_fallback">Perpetual Fallback</option>
            <option value="domain_bound">Domain-Bound (Web)</option>
            <option value="hardware_feature">Hardware Feature</option>
          </select>
        </div>
        <div class="flex items-center gap-3">
          <input
            v-model.number="issueSeats"
            type="number"
            min="1"
            class="w-24 rounded-lg border border-slate-300 px-3 py-2 text-xs"
          />
          <button
            type="submit"
            class="rounded-lg bg-amber-600 px-4 py-2 text-xs font-semibold text-white hover:bg-amber-700"
          >
            Terbitkan
          </button>
          <span class="font-mono text-xs text-slate-600">{{ issueStatus }}</span>
        </div>
      </form>

      <form
        @submit.prevent="saveProxyUpstream"
        class="rounded-xl border border-slate-200 bg-white p-6 space-y-3"
      >
        <h2 class="text-base font-semibold text-slate-900">Package Registry Proxy</h2>
        <div class="grid gap-2 sm:grid-cols-2">
          <select v-model="proxyEco" class="rounded-lg border border-slate-300 px-3 py-2 text-xs">
            <option value="npm">npm</option>
            <option value="cargo">Cargo</option>
            <option value="composer">Composer</option>
            <option value="docker">Docker OCI</option>
            <option value="github">GitHub Private Repo</option>
          </select>
          <input
            v-model="proxyFeature"
            placeholder="Feature flag (opsional)"
            class="rounded-lg border border-slate-300 px-3 py-2 text-xs"
          />
        </div>
        <input
          v-model="proxyUrl"
          required
          placeholder="https://registry.example.com"
          class="w-full rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs"
        />
        <div class="flex items-center gap-3">
          <input
            v-model="proxyToken"
            type="password"
            placeholder="Upstream token (opsional)"
            class="flex-1 rounded-lg border border-slate-300 px-3 py-2 text-xs"
          />
          <button
            type="submit"
            class="rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white"
          >
            Simpan
          </button>
          <span class="text-xs text-slate-600">{{ proxyStatus }}</span>
        </div>
        <p v-if="upstreams.length" class="text-[11px] text-slate-500">
          Terpasang: {{ upstreams.map((u) => `${u.ecosystem} (${u.appId})`).join(", ") }}
        </p>
      </form>
    </div>

    <div class="rounded-xl border border-slate-200 bg-white p-6">
      <h2 class="text-base font-semibold text-slate-900">Daftar Lisensi ({{ licenses.length }})</h2>
      <div class="mt-3 overflow-x-auto">
        <table class="w-full text-left text-xs">
          <thead>
            <tr class="border-b border-slate-200 text-slate-500">
              <th class="py-2">License Key</th>
              <th class="py-2">Email</th>
              <th class="py-2">Tipe</th>
              <th class="py-2">Status</th>
              <th class="py-2">Aksi</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="lic in licenses" :key="lic.id" class="border-b border-slate-100">
              <td class="py-2 font-mono font-semibold text-slate-900">{{ lic.licenseKey }}</td>
              <td class="py-2 text-slate-600">{{ lic.customerEmail }}</td>
              <td class="py-2 text-slate-600">{{ lic.licenseType }} ({{ lic.maxSeats }} seats)</td>
              <td
                class="py-2 font-semibold"
                :class="lic.status === 'ACTIVE' ? 'text-emerald-700' : 'text-red-600'"
              >
                {{ lic.status }}
              </td>
              <td class="py-2">
                <button
                  v-if="lic.status === 'ACTIVE'"
                  @click="revokeLicense(lic.id)"
                  class="rounded border border-red-200 px-2 py-0.5 text-[11px] text-red-600 hover:bg-red-50"
                >
                  Revoke
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>
  </div>
</template>
