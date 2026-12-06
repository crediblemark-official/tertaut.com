<script setup lang="ts">
import { onMounted, ref } from "vue";
import { authClient } from "../lib/auth";

const session = authClient.useSession();

const activeTab = ref<"licensing" | "billing" | "migrator" | "resellers" | "audit">("licensing");
const appId = ref("app_demo");
const publicKey = ref("");

const migrationSource = ref<"lemon_squeezy" | "polar" | "keygen">("lemon_squeezy");
const migrationJson = ref(
  '[\n  { "licenseKey": "LS-OLD-1111-2222", "customerEmail": "user@example.com", "maxSeats": 3 }\n]'
);
const migrationStatus = ref("");

const resellers = ref<any[]>([]);
const domains = ref<any[]>([]);
const auditLogs = ref<any[]>([]);
const licenses = ref<any[]>([]);
const issueEmail = ref("");
const issueType = ref("node_locked");
const issueSeats = ref(3);
const issueStatus = ref("");

async function loadPublicKey() {
  const res = await fetch(`/v1/products/${encodeURIComponent(appId.value)}/public-key`);
  if (res.ok) {
    const data = await res.json();
    publicKey.value = data.publicKeyB64;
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
  } catch (e: any) {
    migrationStatus.value = e.message;
  }
}

async function loadOverview() {
  const [rRes, dRes, aRes, lRes] = await Promise.all([
    fetch("/v1/reseller/orgs"),
    fetch("/v1/domains"),
    fetch("/v1/audit-logs?limit=20"),
    fetch("/v1/licenses"),
  ]);
  if (rRes.ok) resellers.value = (await rRes.json()).resellers || [];
  if (dRes.ok) domains.value = (await dRes.json()).domains || [];
  if (aRes.ok) auditLogs.value = (await aRes.json()).logs || [];
  if (lRes.ok) licenses.value = (await lRes.json()).licenses || [];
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
            <span
              class="flex h-7 w-7 items-center justify-center rounded-md bg-slate-900 text-xs font-bold text-amber-400"
              >T</span
            >
            <span>Tertaut Console</span>
          </a>
          <span class="rounded bg-slate-100 px-2 py-0.5 font-mono text-[11px] text-slate-600"
            >Rust Engine</span
          >
        </div>
        <div class="flex items-center gap-4 text-xs">
          <span class="text-slate-600">{{ session.data?.user?.email || "Vendor Workspace" }}</span>
          <button
            @click="signOut"
            class="rounded border border-slate-200 px-2.5 py-1 font-medium text-slate-700 hover:bg-slate-50"
          >
            Keluar
          </button>
        </div>
      </div>
    </header>

    <div class="mx-auto max-w-6xl px-4 py-8 sm:px-6">
      <div class="flex flex-wrap gap-2 border-b border-slate-200 pb-4">
        <button
          v-for="tab in [
            { id: 'licensing', label: 'Ed25519 & Proxy' },
            { id: 'billing', label: 'Dual-Track Webhooks' },
            { id: 'migrator', label: '1-Click Migrator' },
            { id: 'resellers', label: 'Reseller & Domains' },
            { id: 'audit', label: 'Immutable Audit Log' },
          ]"
          :key="tab.id"
          @click="activeTab = tab.id as any"
          :class="
            activeTab === tab.id
              ? 'bg-slate-900 text-white'
              : 'bg-white text-slate-700 border border-slate-200'
          "
          class="rounded-lg px-3.5 py-2 text-xs font-semibold transition"
        >
          {{ tab.label }}
        </button>
      </div>

      <div v-if="activeTab === 'licensing'" class="mt-6 space-y-6">
        <div class="grid gap-6 md:grid-cols-2">
          <div class="rounded-xl border border-slate-200 bg-white p-6 space-y-3">
            <h2 class="text-base font-semibold text-slate-900">Ed25519 Public Key per Produk</h2>
            <p class="text-xs text-slate-500">
              Embed public key ini ke SDK aplikasi desktop/AI lokal untuk verifikasi offline &lt;1
              ms.
            </p>
            <div class="flex gap-2">
              <input
                v-model="appId"
                class="flex-1 rounded-lg border border-slate-300 px-3 py-2 text-sm"
              />
              <button
                @click="loadPublicKey"
                class="rounded-lg bg-slate-900 px-4 py-2 text-xs font-semibold text-white"
              >
                Ambil Key
              </button>
            </div>
            <p
              v-if="publicKey"
              class="break-all rounded-lg bg-slate-950 p-3 font-mono text-xs text-amber-300"
            >
              {{ publicKey }}
            </p>
          </div>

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
              <select
                v-model="issueType"
                class="rounded-lg border border-slate-300 px-3 py-2 text-xs"
              >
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
                Terbitkan Kunci
              </button>
              <span class="font-mono text-xs text-slate-600">{{ issueStatus }}</span>
            </div>
          </form>
        </div>

        <div class="rounded-xl border border-slate-200 bg-white p-6">
          <h2 class="text-base font-semibold text-slate-900">
            Daftar Lisensi ({{ licenses.length }})
          </h2>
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
                  <td class="py-2 text-slate-600">
                    {{ lic.licenseType }} ({{ lic.maxSeats }} seats)
                  </td>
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

      <div
        v-else-if="activeTab === 'billing'"
        class="mt-6 rounded-xl border border-slate-200 bg-white p-6 space-y-4"
      >
        <h2 class="text-base font-semibold text-slate-900">
          Dual-Track Billing Connectors (1-Klik Webhook)
        </h2>
        <div class="grid gap-4 md:grid-cols-2 text-xs">
          <div class="rounded-lg border border-slate-200 p-4">
            <p class="font-mono font-semibold text-amber-700">TRACK LOKAL (INDONESIA — IDR)</p>
            <ul class="mt-2 space-y-1 text-slate-600">
              <li>
                • Mayar.id: <code class="font-mono">/v1/webhooks/mayar/{{ appId }}</code>
              </li>
              <li>
                • Xendit: <code class="font-mono">/v1/webhooks/xendit/{{ appId }}</code>
              </li>
              <li>
                • Midtrans: <code class="font-mono">/v1/webhooks/midtrans/{{ appId }}</code>
              </li>
            </ul>
          </div>
          <div class="rounded-lg border border-slate-200 p-4">
            <p class="font-mono font-semibold text-amber-700">TRACK GLOBAL (USD / EUR)</p>
            <ul class="mt-2 space-y-1 text-slate-600">
              <li>
                • Polar.sh: <code class="font-mono">/v1/webhooks/polar/{{ appId }}</code>
              </li>
              <li>
                • Creem.io: <code class="font-mono">/v1/webhooks/creem/{{ appId }}</code>
              </li>
              <li>
                • Paddle / Stripe: <code class="font-mono">/v1/webhooks/paddle/{{ appId }}</code>
              </li>
            </ul>
          </div>
        </div>
      </div>

      <div
        v-else-if="activeTab === 'migrator'"
        class="mt-6 rounded-xl border border-slate-200 bg-white p-6 space-y-4"
      >
        <h2 class="text-base font-semibold text-slate-900">1-Click Migrator (Tanpa Ganti Kunci)</h2>
        <select
          v-model="migrationSource"
          class="rounded-lg border border-slate-300 px-3 py-2 text-sm"
        >
          <option value="lemon_squeezy">Lemon Squeezy</option>
          <option value="polar">Polar.sh</option>
          <option value="keygen">Keygen</option>
        </select>
        <textarea
          v-model="migrationJson"
          rows="4"
          class="w-full rounded-lg border border-slate-300 p-3 font-mono text-xs"
        ></textarea>
        <div class="flex items-center gap-4">
          <button
            @click="runMigration"
            class="rounded-lg bg-amber-600 px-4 py-2 text-xs font-semibold text-white hover:bg-amber-700"
          >
            Impor Kunci Lama
          </button>
          <span class="text-xs text-slate-600">{{ migrationStatus }}</span>
        </div>
      </div>

      <div v-else-if="activeTab === 'resellers'" class="mt-6 grid gap-6 md:grid-cols-2">
        <div class="rounded-xl border border-slate-200 bg-white p-6">
          <h2 class="text-base font-semibold text-slate-900">
            Reseller Multi-Tier ({{ resellers.length }})
          </h2>
          <p v-if="resellers.length === 0" class="mt-2 text-xs text-slate-500">
            Belum ada sub-organisasi reseller.
          </p>
          <ul class="mt-3 space-y-2 text-xs">
            <li
              v-for="r in resellers"
              :key="r.id"
              class="flex justify-between rounded bg-slate-50 p-2"
            >
              <span>{{ r.name }} (Tier {{ r.tierLevel }})</span>
              <span class="font-mono">{{ r.usedSeats }}/{{ r.allocatedSeats }} seats</span>
            </li>
          </ul>
        </div>

        <div class="rounded-xl border border-slate-200 bg-white p-6">
          <h2 class="text-base font-semibold text-slate-900">
            Custom Domains ({{ domains.length }})
          </h2>
          <p v-if="domains.length === 0" class="mt-2 text-xs text-slate-500">
            Belum ada custom domain terdaftar.
          </p>
          <ul class="mt-3 space-y-2 text-xs">
            <li
              v-for="d in domains"
              :key="d.id"
              class="flex justify-between rounded bg-slate-50 p-2"
            >
              <span>{{ d.domain }}</span>
              <span :class="d.verified ? 'text-emerald-700' : 'text-amber-700'">
                {{ d.verified ? "Verified" : "Pending DNS" }}
              </span>
            </li>
          </ul>
        </div>
      </div>

      <div v-else class="mt-6 rounded-xl border border-slate-200 bg-white p-6">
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
                <td class="py-2 font-mono text-[11px] text-slate-400">
                  {{ log.entryHash.slice(0, 16) }}...
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  </div>
</template>
