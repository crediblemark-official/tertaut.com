<script setup lang="ts">
import { onMounted, ref } from "vue";
import { authClient } from "../lib/auth";

const session = authClient.useSession();

const activeTab = ref<"licensing" | "billing" | "migrator" | "resellers" | "audit">("licensing");
const appId = ref("app_demo");
const publicKey = ref("");

// Products
const products = ref<any[]>([]);
const newProdName = ref("");
const newProdSlug = ref("");
const newProdType = ref("desktop_onprem");
const prodStatus = ref("");

// Licenses
const licenses = ref<any[]>([]);
const issueEmail = ref("");
const issueType = ref("node_locked");
const issueSeats = ref(3);
const issueStatus = ref("");

// Package Proxy Upstreams
const upstreams = ref<any[]>([]);
const proxyEco = ref("npm");
const proxyUrl = ref("");
const proxyToken = ref("");
const proxyFeature = ref("");
const proxyStatus = ref("");

// Dual-Track Billing Connectors
const connectors = ref<any[]>([]);
const connProvider = ref("mayar");
const connSecret = ref("");
const connApiKey = ref("");
const connStatus = ref("");

// Migrator
const migrationSource = ref<"lemon_squeezy" | "polar" | "keygen">("lemon_squeezy");
const migrationJson = ref('[\n  { "licenseKey": "LS-OLD-1111-2222", "customerEmail": "user@example.com", "maxSeats": 3 }\n]');
const migrationStatus = ref("");

// Resellers & Domains
const resellers = ref<any[]>([]);
const resName = ref("");
const resEmail = ref("");
const resSeats = ref(25);
const resStatus = ref("");

const domains = ref<any[]>([]);
const domName = ref("");
const domStatus = ref("");

const auditLogs = ref<any[]>([]);
const meteringMetrics = ref<any[]>([]);

async function loadOverview() {
  const [pRes, lRes, uRes, cRes, rRes, dRes, aRes, mRes] = await Promise.all([
    fetch("/v1/products"),
    fetch("/v1/licenses"),
    fetch("/v1/proxy-upstreams"),
    fetch("/v1/billing-connectors"),
    fetch("/v1/reseller/orgs"),
    fetch("/v1/domains"),
    fetch("/v1/audit-logs?limit=20"),
    fetch("/v1/metering/summary"),
  ]);
  if (pRes.ok) {
    products.value = (await pRes.json()).products || [];
    if (products.value.length > 0 && appId.value === "app_demo") {
      appId.value = products.value[0].id;
    }
  }
  if (lRes.ok) licenses.value = (await lRes.json()).licenses || [];
  if (uRes.ok) upstreams.value = (await uRes.json()).upstreams || [];
  if (cRes.ok) connectors.value = (await cRes.json()).connectors || [];
  if (rRes.ok) resellers.value = (await rRes.json()).resellers || [];
  if (dRes.ok) domains.value = (await dRes.json()).domains || [];
  if (aRes.ok) auditLogs.value = (await aRes.json()).logs || [];
  if (mRes.ok) meteringMetrics.value = (await mRes.json()).metrics || [];
}

async function verifyDomain(domainId: string) {
  domStatus.value = "Memverifikasi DNS TXT...";
  const res = await fetch(`/v1/domains/${encodeURIComponent(domainId)}/verify`, { method: "POST" });
  const data = await res.json();
  domStatus.value = data.verified
    ? `Terverifikasi: ${data.domain}`
    : `Belum ditemukan TXT (${data.expectedTxt || "cek DNS"})`;
  await loadOverview();
}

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
    appId.value = data.id;
    publicKey.value = data.publicKeyB64;
    prodStatus.value = `Dibuat: ${data.id}`;
    newProdName.value = "";
    newProdSlug.value = "";
    await loadOverview();
  } catch (e: any) {
    prodStatus.value = e.message;
  }
}

async function loadPublicKey() {
  const res = await fetch(`/v1/products/${encodeURIComponent(appId.value)}/public-key`);
  if (res.ok) {
    const data = await res.json();
    publicKey.value = data.publicKeyB64;
  }
}

async function issueLicense() {
  issueStatus.value = "Menerbitkan...";
  try {
    const res = await fetch("/v1/licenses", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: appId.value,
        customerEmail: issueEmail.value,
        licenseType: issueType.value,
        maxSeats: issueSeats.value,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal menerbitkan lisensi");
    issueStatus.value = `Terbit: ${data.licenseKey}`;
    issueEmail.value = "";
    await loadOverview();
  } catch (e: any) {
    issueStatus.value = e.message;
  }
}

async function revokeLicense(id: string) {
  const res = await fetch(`/v1/licenses/${encodeURIComponent(id)}/revoke`, { method: "POST" });
  if (res.ok) await loadOverview();
}

async function saveProxyUpstream() {
  proxyStatus.value = "Menyimpan...";
  try {
    const res = await fetch("/v1/proxy-upstreams", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: appId.value,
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
    await loadOverview();
  } catch (e: any) {
    proxyStatus.value = e.message;
  }
}

async function saveBillingConnector() {
  connStatus.value = "Menyimpan...";
  try {
    const res = await fetch("/v1/billing-connectors", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        provider: connProvider.value,
        webhookSecret: connSecret.value,
        apiKey: connApiKey.value || undefined,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal menyimpan connector");
    connStatus.value = `Aktif (${data.provider} • ${data.track})`;
    connSecret.value = "";
    connApiKey.value = "";
    await loadOverview();
  } catch (e: any) {
    connStatus.value = e.message;
  }
}

async function runMigration() {
  migrationStatus.value = "Mengimpor...";
  try {
    const records = JSON.parse(migrationJson.value);
    const res = await fetch("/v1/migrator/import", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ appId: appId.value, source: migrationSource.value, records }),
    });
    const data = await res.json();
    migrationStatus.value = res.ok
      ? `Berhasil impor ${data.imported} kunci (dilewati: ${data.skippedExisting}).`
      : data?.error?.message || "Gagal impor";
    await loadOverview();
  } catch (e: any) {
    migrationStatus.value = e.message;
  }
}

async function createReseller() {
  resStatus.value = "Menyimpan...";
  try {
    const res = await fetch("/v1/reseller/orgs", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        name: resName.value,
        contactEmail: resEmail.value,
        allocatedSeats: resSeats.value,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal membuat reseller");
    resStatus.value = `Ditambahkan: ${data.name}`;
    resName.value = "";
    resEmail.value = "";
    await loadOverview();
  } catch (e: any) {
    resStatus.value = e.message;
  }
}

async function registerDomain() {
  domStatus.value = "Mendaftarkan...";
  try {
    const res = await fetch("/v1/domains", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: appId.value,
        domain: domName.value,
      }),
    });
    const data = await res.json();
    if (!res.ok) throw new Error(data?.error?.message || "Gagal mendaftarkan domain");
    domStatus.value = `TXT: ${data.txtRecord}`;
    domName.value = "";
    await loadOverview();
  } catch (e: any) {
    domStatus.value = e.message;
  }
}

async function signOut() {
  await authClient.signOut();
  window.location.href = "/login/";
}

onMounted(() => {
  loadOverview();
});
</script>

<template>
  <div class="min-h-screen bg-[#FAF8F5]">
    <header class="border-b border-slate-200 bg-white">
      <div class="mx-auto flex max-w-6xl items-center justify-between px-4 py-3.5 sm:px-6">
        <div class="flex items-center gap-3">
          <a href="/" class="flex items-center gap-2 font-semibold text-slate-900">
            <span class="flex h-7 w-7 items-center justify-center rounded-md bg-slate-900 text-xs font-bold text-amber-400">T</span>
            <span>Tertaut Console</span>
          </a>
          <span class="rounded bg-slate-100 px-2 py-0.5 font-mono text-[11px] text-slate-600">Rust Engine</span>
        </div>
        <div class="flex items-center gap-4 text-xs">
          <span class="text-slate-600">{{ session.data?.user?.email || "Vendor Workspace" }}</span>
          <button @click="signOut" class="rounded border border-slate-200 px-2.5 py-1 font-medium text-slate-700 hover:bg-slate-50">
            Keluar
          </button>
        </div>
      </div>
    </header>

    <div class="mx-auto max-w-6xl px-4 py-8 sm:px-6">
      <div class="flex flex-wrap items-center justify-between gap-4 border-b border-slate-200 pb-4">
        <div class="flex flex-wrap gap-2">
          <button
            v-for="tab in [
              { id: 'licensing', label: 'Produk, Lisensi & Proxy' },
              { id: 'billing', label: 'Dual-Track Billing' },
              { id: 'migrator', label: '1-Click Migrator' },
              { id: 'resellers', label: 'Reseller & Domains' },
              { id: 'audit', label: 'Immutable Audit Log' },
            ]"
            :key="tab.id"
            @click="activeTab = tab.id as any"
            :class="activeTab === tab.id ? 'bg-slate-900 text-white' : 'bg-white text-slate-700 border border-slate-200'"
            class="rounded-lg px-3.5 py-2 text-xs font-semibold transition"
          >
            {{ tab.label }}
          </button>
        </div>
        <div class="flex items-center gap-2 text-xs">
          <span class="text-slate-500">App aktif:</span>
          <select v-if="products.length > 0" v-model="appId" class="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 font-mono text-xs">
            <option v-for="p in products" :key="p.id" :value="p.id">{{ p.name }} ({{ p.id }})</option>
          </select>
          <input v-else v-model="appId" class="w-36 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 font-mono text-xs" />
        </div>
      </div>

      <!-- TAB: LICENSING, PRODUCTS & PACKAGE PROXY -->
      <div v-if="activeTab === 'licensing'" class="mt-6 space-y-6">
        <div class="grid gap-6 md:grid-cols-2">
          <form @submit.prevent="createProduct" class="rounded-xl border border-slate-200 bg-white p-6 space-y-3">
            <h2 class="text-base font-semibold text-slate-900">Buat Produk Baru</h2>
            <div class="grid gap-2 sm:grid-cols-2">
              <input v-model="newProdName" required placeholder="Nama Produk (mis. Studio Audio)" class="rounded-lg border border-slate-300 px-3 py-2 text-xs" />
              <input v-model="newProdSlug" required placeholder="slug-produk" class="rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs" />
            </div>
            <div class="flex items-center gap-3">
              <select v-model="newProdType" class="rounded-lg border border-slate-300 px-3 py-2 text-xs">
                <option value="desktop_onprem">Desktop / Plugin / AI Lokal</option>
                <option value="saas_web">Web / SaaS / Self-Hosted</option>
              </select>
              <button type="submit" class="rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white">Buat Produk</button>
              <span class="font-mono text-xs text-slate-600">{{ prodStatus }}</span>
            </div>
          </form>

          <div class="rounded-xl border border-slate-200 bg-white p-6 space-y-3">
            <h2 class="text-base font-semibold text-slate-900">Ed25519 Offline Public Key</h2>
            <p class="text-xs text-slate-500">Embed public key ini ke SDK aplikasi untuk verifikasi offline &lt;1 ms.</p>
            <div class="flex gap-2">
              <input v-model="appId" class="flex-1 rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs" />
              <button @click="loadPublicKey" class="rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white">Ambil Key</button>
            </div>
            <p v-if="publicKey" class="break-all rounded-lg bg-slate-950 p-3 font-mono text-xs text-amber-300">{{ publicKey }}</p>
          </div>
        </div>

        <div class="grid gap-6 md:grid-cols-2">
          <form @submit.prevent="issueLicense" class="rounded-xl border border-slate-200 bg-white p-6 space-y-3">
            <h2 class="text-base font-semibold text-slate-900">Terbitkan Lisensi Baru</h2>
            <div class="grid gap-2 sm:grid-cols-2">
              <input v-model="issueEmail" type="email" required placeholder="customer@email.com" class="rounded-lg border border-slate-300 px-3 py-2 text-xs" />
              <select v-model="issueType" class="rounded-lg border border-slate-300 px-3 py-2 text-xs">
                <option value="node_locked">Node-Locked</option>
                <option value="floating">Floating Lease</option>
                <option value="perpetual_fallback">Perpetual Fallback</option>
                <option value="domain_bound">Domain-Bound (Web)</option>
                <option value="hardware_feature">Hardware Feature</option>
              </select>
            </div>
            <div class="flex items-center gap-3">
              <input v-model.number="issueSeats" type="number" min="1" class="w-24 rounded-lg border border-slate-300 px-3 py-2 text-xs" />
              <button type="submit" class="rounded-lg bg-amber-600 px-4 py-2 text-xs font-semibold text-white hover:bg-amber-700">Terbitkan Kunci</button>
              <span class="font-mono text-xs text-slate-600">{{ issueStatus }}</span>
            </div>
          </form>

          <form @submit.prevent="saveProxyUpstream" class="rounded-xl border border-slate-200 bg-white p-6 space-y-3">
            <h2 class="text-base font-semibold text-slate-900">Package Registry Proxy</h2>
            <div class="grid gap-2 sm:grid-cols-2">
              <select v-model="proxyEco" class="rounded-lg border border-slate-300 px-3 py-2 text-xs">
                <option value="npm">npm</option>
                <option value="cargo">Cargo</option>
                <option value="composer">Composer</option>
                <option value="docker">Docker OCI</option>
                <option value="github">GitHub Private Repo</option>
              </select>
              <input v-model="proxyFeature" placeholder="Feature flag (opsional)" class="rounded-lg border border-slate-300 px-3 py-2 text-xs" />
            </div>
            <input v-model="proxyUrl" required placeholder="https://registry.example.com" class="w-full rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs" />
            <div class="flex items-center gap-3">
              <input v-model="proxyToken" type="password" placeholder="Upstream token (opsional)" class="flex-1 rounded-lg border border-slate-300 px-3 py-2 text-xs" />
              <button type="submit" class="rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white">Simpan</button>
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
                  <td class="py-2 font-semibold" :class="lic.status === 'ACTIVE' ? 'text-emerald-700' : 'text-red-600'">{{ lic.status }}</td>
                  <td class="py-2">
                    <button v-if="lic.status === 'ACTIVE'" @click="revokeLicense(lic.id)" class="rounded border border-red-200 px-2 py-0.5 text-[11px] text-red-600 hover:bg-red-50">
                      Revoke
                    </button>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </div>

      <!-- TAB: DUAL-TRACK BILLING CONNECTORS -->
      <div v-else-if="activeTab === 'billing'" class="mt-6 grid gap-6 md:grid-cols-2">
        <form @submit.prevent="saveBillingConnector" class="rounded-xl border border-slate-200 bg-white p-6 space-y-3">
          <h2 class="text-base font-semibold text-slate-900">Konfigurasi Konektor 1-Klik</h2>
          <select v-model="connProvider" class="w-full rounded-lg border border-slate-300 px-3 py-2 text-sm">
            <option value="mayar">Mayar.id (Lokal ID — Indie tanpa PT/CV)</option>
            <option value="xendit">Xendit (Lokal ID — PT/CV)</option>
            <option value="midtrans">Midtrans (Lokal ID — PT/CV)</option>
            <option value="polar">Polar.sh (Global MoR — USD/EUR)</option>
            <option value="creem">Creem.io (Global MoR — USD/EUR)</option>
            <option value="paddle">Paddle (Global MoR — USD/EUR)</option>
            <option value="stripe">Stripe (Global)</option>
          </select>
          <input v-model="connSecret" required type="password" placeholder="Webhook Secret / Verification Token" class="w-full rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs" />
          <input v-model="connApiKey" type="password" placeholder="API Key (opsional)" class="w-full rounded-lg border border-slate-300 px-3 py-2 font-mono text-xs" />
          <div class="flex items-center gap-3">
            <button type="submit" class="rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white">Simpan Konektor</button>
            <span class="text-xs text-slate-600">{{ connStatus }}</span>
          </div>
        </form>

        <div class="rounded-xl border border-slate-200 bg-white p-6 space-y-4">
          <h2 class="text-base font-semibold text-slate-900">Webhook Endpoint &amp; Status ({{ connectors.length }})</h2>
          <code class="block rounded-lg bg-slate-100 p-3 font-mono text-xs text-slate-800">
            POST /v1/webhooks/{{ connProvider }}/{{ appId }}
          </code>
          <ul class="space-y-2 text-xs">
            <li v-for="c in connectors" :key="c.id" class="flex justify-between rounded bg-slate-50 p-2">
              <span class="font-semibold uppercase">{{ c.provider }}</span>
              <span class="font-mono text-slate-600">{{ c.track }} • {{ c.enabled ? "Aktif" : "Nonaktif" }}</span>
            </li>
          </ul>
        </div>
      </div>

      <!-- TAB: 1-CLICK MIGRATOR -->
      <div v-else-if="activeTab === 'migrator'" class="mt-6 rounded-xl border border-slate-200 bg-white p-6 space-y-4">
        <h2 class="text-base font-semibold text-slate-900">1-Click Migrator (Tanpa Ganti Kunci)</h2>
        <select v-model="migrationSource" class="rounded-lg border border-slate-300 px-3 py-2 text-sm">
          <option value="lemon_squeezy">Lemon Squeezy</option>
          <option value="polar">Polar.sh</option>
          <option value="keygen">Keygen</option>
        </select>
        <textarea v-model="migrationJson" rows="4" class="w-full rounded-lg border border-slate-300 p-3 font-mono text-xs"></textarea>
        <div class="flex items-center gap-4">
          <button @click="runMigration" class="rounded-lg bg-amber-600 px-4 py-2 text-xs font-semibold text-white hover:bg-amber-700">
            Impor Kunci Lama
          </button>
          <span class="text-xs text-slate-600">{{ migrationStatus }}</span>
        </div>
      </div>

      <!-- TAB: RESELLER & CUSTOM DOMAINS -->
      <div v-else-if="activeTab === 'resellers'" class="mt-6 grid gap-6 md:grid-cols-2">
        <div class="rounded-xl border border-slate-200 bg-white p-6 space-y-4">
          <h2 class="text-base font-semibold text-slate-900">Reseller Multi-Tier ({{ resellers.length }})</h2>
          <form @submit.prevent="createReseller" class="space-y-2">
            <input v-model="resName" required placeholder="Nama Mitra / Distributor" class="w-full rounded-lg border border-slate-300 px-3 py-1.5 text-xs" />
            <div class="flex gap-2">
              <input v-model="resEmail" type="email" required placeholder="mitra@email.com" class="flex-1 rounded-lg border border-slate-300 px-3 py-1.5 text-xs" />
              <input v-model.number="resSeats" type="number" min="1" class="w-20 rounded-lg border border-slate-300 px-3 py-1.5 text-xs" />
              <button type="submit" class="rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-semibold text-white">Tambah</button>
            </div>
            <p v-if="resStatus" class="text-xs text-slate-600">{{ resStatus }}</p>
          </form>
          <ul class="space-y-2 text-xs">
            <li v-for="r in resellers" :key="r.id" class="flex justify-between rounded bg-slate-50 p-2">
              <span>{{ r.name }} (Tier {{ r.tierLevel }})</span>
              <span class="font-mono">{{ r.usedSeats }}/{{ r.allocatedSeats }} seats</span>
            </li>
          </ul>
        </div>

        <div class="rounded-xl border border-slate-200 bg-white p-6 space-y-4">
          <h2 class="text-base font-semibold text-slate-900">Custom Domains ({{ domains.length }})</h2>
          <form @submit.prevent="registerDomain" class="space-y-2">
            <div class="flex gap-2">
              <input v-model="domName" required placeholder="portal.domainanda.com" class="flex-1 rounded-lg border border-slate-300 px-3 py-1.5 text-xs" />
              <button type="submit" class="rounded-lg bg-slate-900 px-3 py-1.5 text-xs font-semibold text-white">Daftarkan</button>
            </div>
            <p v-if="domStatus" class="break-all font-mono text-[11px] text-amber-700">{{ domStatus }}</p>
          </form>
          <ul class="space-y-2 text-xs">
            <li v-for="d in domains" :key="d.id" class="flex items-center justify-between rounded bg-slate-50 p-2">
              <span>{{ d.domain }}</span>
              <div class="flex items-center gap-2">
                <span :class="d.verified ? 'text-emerald-700' : 'text-amber-700'">{{ d.verified ? "Verified" : "Pending DNS" }}</span>
                <button
                  v-if="!d.verified"
                  @click="verifyDomain(d.id)"
                  class="rounded border border-slate-300 bg-white px-2 py-0.5 text-[11px] font-medium text-slate-700 hover:bg-slate-100"
                >
                  Cek DNS
                </button>
              </div>
            </li>
          </ul>
        </div>
      </div>

      <!-- TAB: IMMUTABLE AUDIT LOG & METERING -->
      <div v-else class="mt-6 space-y-6">
        <div class="rounded-xl border border-slate-200 bg-white p-6">
          <h2 class="text-base font-semibold text-slate-900">Local-First Usage Metering Summary</h2>
          <p v-if="meteringMetrics.length === 0" class="mt-2 text-xs text-slate-500">Belum ada data pemakaian yang disinkronkan dari SDK.</p>
          <div v-else class="mt-3 grid gap-3 sm:grid-cols-3">
            <div v-for="m in meteringMetrics" :key="m.metricKey" class="rounded-lg border border-slate-200 bg-slate-50 p-3">
              <p class="font-mono text-xs text-slate-500">{{ m.metricKey }}</p>
              <p class="mt-1 text-xl font-bold text-slate-900">{{ m.totalUsage }}</p>
              <p class="text-[11px] text-slate-500">{{ m.eventCount }} events</p>
            </div>
          </div>
        </div>

        <div class="rounded-xl border border-slate-200 bg-white p-6">
          <h2 class="text-base font-semibold text-slate-900">Immutable Audit Logs</h2>
        <div class="mt-3 overflow-x-auto">
          <table class="w-full text-left text-xs">
            <thead>
              <tr class="border-b border-slate-200 text-slate-500">
                <th class="py-2">Action</th>
                <th class="py-2">Actor</th>
                <th class="py-2">Resource</th>
                <th class="py-2">Entry Hash</th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="log in auditLogs" :key="log.id" class="border-b border-slate-100">
                <td class="py-2 font-medium text-slate-800">{{ log.action }}</td>
                <td class="py-2 text-slate-600">{{ log.actorType }}:{{ log.actorId }}</td>
                <td class="py-2 font-mono text-slate-600">{{ log.resourceId }}</td>
                <td class="py-2 font-mono text-[11px] text-slate-400">{{ log.entryHash.slice(0, 16) }}...</td>
              </tr>
            </tbody>
          </table>
        </div>
        </div>
      </div>
    </div>
  </div>
</template>
