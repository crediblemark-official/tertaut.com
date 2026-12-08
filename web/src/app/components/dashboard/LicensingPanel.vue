<script setup lang="ts">
import { ref } from "vue";
import { apiJson, extractApiError } from "../../lib/api";
import { useLicensingPanel } from "../../composables/useLicensingPanel";
import AppIcon from "../AppIcon.vue";
import AppBadge from "../common/AppBadge.vue";
import IssueLicenseSheet from "./licensing/IssueLicenseSheet.vue";
import LicenseInspector from "./licensing/LicenseInspector.vue";
import PackageProxyTab from "./licensing/PackageProxyTab.vue";

const props = defineProps<{
  appId: string;
  publicKey: string;
  licenses: any[];
  upstreams?: any[];
  proxyOnly?: boolean;
  issueModalOpen?: boolean;
}>();

const emit = defineEmits<{
  closeIssueModal: [];
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const {
  search,
  sortKey,
  sortDir,
  toggleSort,
  toggleLicense,
  closeInspector,
  revoking,
  inlineEmail,
  inlineType,
  inlineSeats,
  inlineExpiryDays,
  inlineDomain,
  issuing,
  activations,
  loadingActivations,
  unlinkingActId,
  filteredLicenses,
  selectedLicense,
  copyText,
  issueInline,
  revokeSelected,
  reactivateSelected,
  unlinkActivation,
} = useLicensingPanel(
  () => props.appId,
  () => props.licenses,
  () => Boolean(props.proxyOnly),
  () => emit("refresh"),
  (m, v) => emit("toast", m, v)
);

const simulating = ref(false);

async function simulatePurchase() {
  simulating.value = true;
  try {
    const data = await apiJson<any>("/v1/checkout/complete", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        appId: props.appId,
        customerEmail: `pembeli.${Math.floor(Math.random() * 900 + 100)}@contoh.id`,
        paymentMethod: "qris",
        testMode: true,
      }),
    });
    emit("toast", `Simulasi Test Mode sukses: ${data.licenseKey || "lisensi terbit"}`, "success");
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal menjalankan simulasi"), "error");
  } finally {
    simulating.value = false;
  }
}
</script>

<template>
  <PackageProxyTab
    v-if="proxyOnly"
    :appId="appId"
    :upstreams="upstreams || []"
    @toast="(m, v) => emit('toast', m, v)"
    @refresh="emit('refresh')"
  />

  <div v-else class="bg-surface">
    <div
      :class="
        selectedLicense
          ? 'lg:grid lg:grid-cols-[1.6fr_1fr]'
          : 'lg:flex lg:items-stretch lg:justify-between'
      "
      class="border-b border-slate-950 bg-slate-50"
    >
      <div :class="selectedLicense ? 'lg:border-r-2 lg:border-slate-950' : ''">
        <slot name="tabs" />
      </div>
      <div
        :class="selectedLicense ? '' : 'lg:border-l-2 lg:border-slate-950'"
        class="flex items-center gap-2 border-t-2 border-slate-950 px-4 py-1.5 lg:border-t-0 lg:px-5"
      >
        <AppIcon name="search" :size="14" class="shrink-0 text-slate-500" />
        <input
          v-model="search"
          type="text"
          aria-label="Filter lisensi"
          placeholder="Cari kunci atau email..."
          class="min-h-[36px] w-full bg-transparent text-xs text-slate-950 placeholder:text-slate-500 focus:outline-none lg:w-56"
        />
        <button
          type="button"
          :disabled="simulating"
          @click="simulatePurchase"
          class="inline-flex min-h-[32px] shrink-0 items-center gap-1.5 border-2 border-slate-950 bg-amber-400 px-3 text-xs font-bold text-slate-950 wa-btn-neo transition hover:bg-amber-300 disabled:opacity-50"
        >
          <AppIcon name="zap" :size="13" />
          <span>{{ simulating ? "Memproses..." : "Simulasi" }}</span>
        </button>
      </div>
    </div>

    <div
      :class="selectedLicense ? 'lg:grid-cols-[1.6fr_1fr]' : 'lg:grid-cols-1'"
      class="grid grid-cols-1 divide-y divide-slate-950 lg:divide-y-0"
    >
      <div :class="selectedLicense ? 'lg:border-r-2 lg:border-slate-950' : ''" class="min-w-0">
        <div class="overflow-x-auto">
          <table class="w-full border-collapse text-left">
            <thead>
              <tr
                class="h-10 border-b border-slate-950 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
              >
                <th
                  v-for="col in [
                    { key: 'licenseKey', label: 'Kunci', right: false },
                    { key: 'customerEmail', label: 'Pelanggan', right: false },
                    { key: 'licenseType', label: 'Model', right: false },
                    { key: 'status', label: 'Status', right: true },
                  ] as const"
                  :key="col.key"
                  :aria-sort="
                    sortKey === col.key ? (sortDir === 'asc' ? 'ascending' : 'descending') : 'none'
                  "
                  :class="col.right ? 'text-right' : ''"
                  class="px-4 lg:px-5"
                >
                  <button
                    type="button"
                    @click="toggleSort(col.key)"
                    :class="col.right ? 'ml-auto' : ''"
                    class="inline-flex items-center gap-1 font-mono uppercase tracking-wider hover:text-slate-950"
                  >
                    <span>{{ col.label }}</span>
                    <span
                      class="text-[10px]"
                      :class="sortKey === col.key ? 'text-amber-700' : 'text-slate-400'"
                    >
                      {{ sortKey === col.key ? (sortDir === "asc" ? "↑" : "↓") : "↕" }}
                    </span>
                  </button>
                </th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-200 text-xs">
              <tr v-if="filteredLicenses.length === 0">
                <td colspan="4" class="py-10 text-center text-slate-600">
                  Belum ada lisensi yang cocok.
                </td>
              </tr>
              <tr
                v-for="l in filteredLicenses"
                :key="l.id"
                tabindex="0"
                role="button"
                @click="toggleLicense(l.id)"
                @keydown.enter.prevent="toggleLicense(l.id)"
                :class="selectedLicense?.id === l.id ? 'bg-amber-50' : 'hover:bg-slate-50'"
                class="h-12 cursor-pointer transition-colors"
              >
                <td class="px-4 lg:px-5">
                  <div class="inline-flex items-center gap-1.5">
                    <span class="font-mono font-bold text-slate-950">{{ l.licenseKey }}</span>
                    <button
                      type="button"
                      aria-label="Salin kunci"
                      @click.stop="copyText(l.licenseKey, `Kunci ${l.licenseKey} disalin`)"
                      class="inline-flex min-h-[28px] min-w-[28px] items-center justify-center rounded-none text-slate-500 hover:bg-slate-200 hover:text-slate-950"
                    >
                      <AppIcon name="copy" :size="12" />
                    </button>
                  </div>
                </td>
                <td class="max-w-[160px] truncate px-4 text-slate-700 lg:px-5">
                  {{ l.customerEmail }}
                </td>
                <td class="px-4 font-mono text-slate-600 lg:px-5">{{ l.licenseType }}</td>
                <td class="px-4 text-right lg:px-5">
                  <AppBadge variant="signal" :tone="l.status === 'ACTIVE' ? 'success' : 'danger'">{{
                    l.status
                  }}</AppBadge>
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <LicenseInspector
        v-if="selectedLicense"
        :appId="appId"
        :publicKey="publicKey"
        :license="selectedLicense"
        :activations="activations"
        :loadingActivations="loadingActivations"
        :revoking="revoking"
        :unlinkingActId="unlinkingActId"
        @close="closeInspector"
        @revoke="revokeSelected"
        @reactivate="reactivateSelected"
        @unlink="unlinkActivation"
        @copyJson="(j) => copyText(j, 'Metadata JSON disalin')"
      />
    </div>

    <IssueLicenseSheet
      :open="Boolean(issueModalOpen)"
      :email="inlineEmail"
      :licenseType="inlineType"
      :seats="inlineSeats"
      :expiryDays="inlineExpiryDays"
      :domain="inlineDomain"
      :issuing="issuing"
      @update:email="(v) => (inlineEmail = v)"
      @update:licenseType="(v) => (inlineType = v)"
      @update:seats="(v) => (inlineSeats = v)"
      @update:expiryDays="(v) => (inlineExpiryDays = v)"
      @update:domain="(v) => (inlineDomain = v)"
      @close="emit('closeIssueModal')"
      @submit="
        async () => {
          await issueInline();
          emit('closeIssueModal');
        }
      "
    />
  </div>
</template>
