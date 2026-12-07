<script setup lang="ts">
import { onMounted, ref } from "vue";
import { authClient } from "../lib/auth";
import LicensingPanel from "../components/dashboard/LicensingPanel.vue";
import BillingPanel from "../components/dashboard/BillingPanel.vue";
import MigratorPanel from "../components/dashboard/MigratorPanel.vue";
import ResellersDomainsPanel from "../components/dashboard/ResellersDomainsPanel.vue";
import AuditMeteringPanel from "../components/dashboard/AuditMeteringPanel.vue";

const session = authClient.useSession();
const activeTab = ref<"licensing" | "billing" | "migrator" | "resellers" | "audit">("licensing");
const appId = ref("app_demo");

const products = ref<any[]>([]);
const licenses = ref<any[]>([]);
const upstreams = ref<any[]>([]);
const connectors = ref<any[]>([]);
const resellers = ref<any[]>([]);
const domains = ref<any[]>([]);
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

async function signOut() {
  await authClient.signOut();
  window.location.href = "/login/";
}

onMounted(loadOverview);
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
      <div class="flex flex-wrap items-center justify-between gap-4 border-b border-slate-200 pb-4">
        <div class="flex flex-wrap gap-2">
          <button
            v-for="tab in [
              { id: 'licensing', label: 'Produk, Lisensi & Proxy' },
              { id: 'billing', label: 'Dual-Track Billing' },
              { id: 'migrator', label: '1-Click Migrator' },
              { id: 'resellers', label: 'Reseller & Domains' },
              { id: 'audit', label: 'Audit & Metering' },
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
        <div class="flex items-center gap-2 text-xs">
          <span class="text-slate-500">App:</span>
          <select
            v-if="products.length > 0"
            v-model="appId"
            class="rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 font-mono text-xs"
          >
            <option v-for="p in products" :key="p.id" :value="p.id">
              {{ p.name }} ({{ p.id }})
            </option>
          </select>
          <input
            v-else
            v-model="appId"
            class="w-36 rounded-lg border border-slate-300 bg-white px-2.5 py-1.5 font-mono text-xs"
          />
        </div>
      </div>

      <div class="mt-6">
        <LicensingPanel
          v-if="activeTab === 'licensing'"
          v-model:appId="appId"
          :licenses="licenses"
          :upstreams="upstreams"
          @refresh="loadOverview"
        />
        <BillingPanel
          v-else-if="activeTab === 'billing'"
          :appId="appId"
          :connectors="connectors"
          @refresh="loadOverview"
        />
        <MigratorPanel
          v-else-if="activeTab === 'migrator'"
          :appId="appId"
          @refresh="loadOverview"
        />
        <ResellersDomainsPanel
          v-else-if="activeTab === 'resellers'"
          :appId="appId"
          :resellers="resellers"
          :domains="domains"
          @refresh="loadOverview"
        />
        <AuditMeteringPanel v-else :meteringMetrics="meteringMetrics" :auditLogs="auditLogs" />
      </div>
    </div>
  </div>
</template>
