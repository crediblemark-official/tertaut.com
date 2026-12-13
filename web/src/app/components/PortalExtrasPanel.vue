<script setup lang="ts">
import { onMounted, ref } from "vue";
import { apiJson, formatCurrency } from "../lib/api";
import { useI18n } from "../composables/useI18n";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";

const { t } = useI18n();

export interface PortalInvoice {
  id: string;
  source: string;
  title: string;
  reference: string | null;
  provider: string;
  amount: number;
  currency: string;
  status: string;
  createdAt: string;
}

export interface PortalRelease {
  id: string;
  appId: string;
  productName: string;
  version: string;
  platform: string;
  artifactUrl: string;
  sha256: string | null;
  notes: string | null;
  createdAt: string;
}

const props = defineProps<{
  sessionToken: string;
}>();

const invoices = ref<PortalInvoice[]>([]);
const releases = ref<PortalRelease[]>([]);

onMounted(async () => {
  if (!props.sessionToken) return;
  const headers = { Authorization: `Bearer ${props.sessionToken}` };
  const [invRes, relRes] = await Promise.all([
    apiJson<any>("/v1/portal/invoices", { headers }).catch(() => ({ invoices: [] })),
    apiJson<any>("/v1/portal/releases", { headers }).catch(() => ({ releases: [] })),
  ]);
  invoices.value = invRes.invoices || [];
  releases.value = relRes.releases || [];
});

function safeUrl(raw: string): string | null {
  try {
    const parsed = new URL(raw, window.location.origin);
    return parsed.protocol === "http:" || parsed.protocol === "https:" ? parsed.toString() : null;
  } catch {
    return null;
  }
}

function downloadReceipt(inv: PortalInvoice) {
  const lines = [
    `TERTAUT RECEIPT`,
    `ID: ${inv.id}`,
    `Item: ${inv.title}`,
    `Ref: ${inv.reference || "-"}`,
    `Amount: ${formatCurrency(inv.amount, inv.currency)}`,
    `Status: ${inv.status.toUpperCase()}`,
    `Provider: ${inv.provider}`,
    `Date: ${new Date(inv.createdAt).toLocaleString()}`,
  ].join("\n");
  const blob = new Blob([lines], { type: "text/plain;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `receipt-${inv.id}.txt`;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}
</script>

<template>
  <div class="divide-y-2 divide-slate-950 border-t-2 border-slate-950">
    <!-- Releases -->
    <div class="p-4 sm:p-6">
      <h2 class="font-mono text-xs font-extrabold uppercase tracking-wider text-slate-950">
        {{ t("portalExtras.releasesTitle", { count: releases.length }) }}
      </h2>
      <p v-if="!releases.length" class="mt-2 text-xs text-slate-600">
        {{ t("portalExtras.releasesEmpty") }}
      </p>
      <ul v-else class="mt-3 divide-y divide-slate-200 border-y border-slate-300">
        <li
          v-for="rel in releases"
          :key="rel.id"
          class="flex flex-wrap items-center justify-between gap-3 py-3 text-xs"
        >
          <div class="min-w-0 flex-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="font-bold text-slate-950">{{ rel.productName }}</span>
              <AppBadge tone="info">v{{ rel.version }}</AppBadge>
              <AppBadge tone="neutral">{{ rel.platform }}</AppBadge>
            </div>
            <p v-if="rel.sha256" class="mt-1 truncate font-mono text-[11px] text-slate-500">
              SHA256: {{ rel.sha256 }}
            </p>
          </div>
          <a
            v-if="safeUrl(rel.artifactUrl)"
            :href="safeUrl(rel.artifactUrl)!"
            target="_blank"
            rel="noopener noreferrer"
          >
            <AppButton size="sm" variant="accent">{{ t("portalExtras.downloadBtn") }}</AppButton>
          </a>
        </li>
      </ul>
    </div>

    <!-- Invoices / Transaction History -->
    <div class="p-4 sm:p-6">
      <h2 class="font-mono text-xs font-extrabold uppercase tracking-wider text-slate-950">
        {{ t("portalExtras.invoicesTitle", { count: invoices.length }) }}
      </h2>
      <p v-if="!invoices.length" class="mt-2 text-xs text-slate-600">
        {{ t("portalExtras.invoicesEmpty") }}
      </p>
      <ul v-else class="mt-3 divide-y divide-slate-200 border-y border-slate-300">
        <li
          v-for="inv in invoices"
          :key="inv.id"
          class="flex flex-wrap items-center justify-between gap-3 py-3 text-xs"
        >
          <div class="min-w-0 flex-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="font-bold text-slate-950">{{ inv.title }}</span>
              <AppBadge :tone="inv.status === 'paid' ? 'success' : 'warning'">
                {{ inv.status.toUpperCase() }}
              </AppBadge>
            </div>
            <p class="mt-0.5 font-mono text-[11px] text-slate-600">
              {{ formatCurrency(inv.amount, inv.currency) }} · {{ inv.provider }} ·
              {{ new Date(inv.createdAt).toLocaleDateString() }}
            </p>
          </div>
          <AppButton size="sm" variant="secondary" @click="downloadReceipt(inv)">{{
            t("portalExtras.receiptBtn")
          }}</AppButton>
        </li>
      </ul>
    </div>
  </div>
</template>
