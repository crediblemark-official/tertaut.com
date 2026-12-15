<script setup lang="ts">
import { onMounted, ref } from "vue";
import { apiJson, copyText, formatCurrency } from "../lib/api";
import { downloadPortalReceipt } from "../lib/portalReceipt";
import type { PortalInvoice, PortalRelease } from "../lib/portalTypes";
import { useI18n } from "../composables/useI18n";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";

export type { PortalInvoice, PortalRelease };

const { locale, t } = useI18n();

const props = withDefaults(
  defineProps<{
    sessionToken: string;
    email?: string;
    brandName?: string | null;
    section?: "all" | "releases" | "invoices";
  }>(),
  {
    email: "",
    brandName: null,
    section: "all",
  }
);

const emit = defineEmits<{
  loaded: [counts: { releases: number; invoices: number }];
}>();

const invoices = ref<PortalInvoice[]>([]);
const releases = ref<PortalRelease[]>([]);
const loading = ref(false);
const loadError = ref("");
const copiedShaId = ref<string | null>(null);

onMounted(async () => {
  if (!props.sessionToken) return;
  loading.value = true;
  loadError.value = "";
  const headers = { Authorization: `Bearer ${props.sessionToken}` };
  let hadError = false;
  const [invRes, relRes] = await Promise.all([
    apiJson<any>("/v1/portal/invoices", { headers }).catch(() => {
      hadError = true;
      return { invoices: [] };
    }),
    apiJson<any>("/v1/portal/releases", { headers }).catch(() => {
      hadError = true;
      return { releases: [] };
    }),
  ]);
  invoices.value = invRes.invoices || [];
  releases.value = relRes.releases || [];
  if (hadError) loadError.value = t("portalExtras.loadError");
  emit("loaded", { releases: releases.value.length, invoices: invoices.value.length });
  loading.value = false;
});

function safeUrl(raw: string): string | null {
  try {
    const parsed = new URL(raw, window.location.origin);
    return parsed.protocol === "http:" || parsed.protocol === "https:" ? parsed.toString() : null;
  } catch {
    return null;
  }
}

function formatDate(raw: string): string {
  const d = new Date(raw);
  if (Number.isNaN(d.getTime())) return raw;
  return d.toLocaleDateString(locale.value === "en" ? "en-US" : "id-ID", {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
}

async function copySha(id: string, sha: string) {
  if (await copyText(sha)) {
    copiedShaId.value = id;
    setTimeout(() => {
      if (copiedShaId.value === id) copiedShaId.value = null;
    }, 1500);
  }
}

function downloadReceipt(inv: PortalInvoice) {
  downloadPortalReceipt(inv, {
    locale: locale.value,
    brandName: props.brandName,
    email: props.email,
    labels: {
      title: t("portalExtras.receiptTitle"),
      id: t("portalExtras.receiptId"),
      item: t("portalExtras.receiptItem"),
      reference: t("portalExtras.receiptRef"),
      customer: t("portalExtras.receiptCustomer"),
      provider: t("portalExtras.receiptProvider"),
      status: t("portalExtras.receiptStatus"),
      date: t("portalExtras.receiptDate"),
      printBtn: t("portalExtras.receiptPrintBtn"),
    },
  });
}
</script>

<template>
  <div class="divide-y-2 divide-slate-950 border-t-2 border-slate-950">
    <div v-if="loading" class="px-4 py-4 font-mono text-xs text-slate-600 sm:px-6">
      {{ t("portalExtras.loading") }}
    </div>
    <div
      v-else-if="loadError"
      class="bg-amber-50 px-4 py-3 text-xs font-medium text-amber-950 sm:px-6"
    >
      {{ loadError }}
    </div>

    <div v-if="props.section === 'all' || props.section === 'releases'" class="p-4 sm:p-6">
      <h2 class="font-mono text-xs font-extrabold uppercase tracking-wider text-slate-950">
        {{ t("portalExtras.releasesTitle", { count: releases.length }) }}
      </h2>
      <p v-if="!releases.length && !loading" class="mt-2 text-xs text-slate-600">
        {{ t("portalExtras.releasesEmpty") }}
      </p>
      <ul
        v-else-if="releases.length"
        class="mt-3 divide-y divide-slate-200 border-y border-slate-300"
      >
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
            <p v-if="rel.notes" class="mt-1 text-xs leading-relaxed text-slate-600">
              {{ rel.notes }}
            </p>
            <div v-if="rel.sha256" class="mt-1 flex flex-wrap items-center gap-2">
              <p class="truncate font-mono text-[11px] text-slate-500">SHA256: {{ rel.sha256 }}</p>
              <button
                type="button"
                class="inline-flex min-h-[44px] items-center px-2 font-mono text-[11px] font-bold text-amber-700 underline hover:text-amber-800 sm:min-h-0 sm:px-0 sm:py-1"
                @click="copySha(rel.id, rel.sha256)"
              >
                {{
                  copiedShaId === rel.id ? t("portalExtras.copiedSha") : t("portalExtras.copySha")
                }}
              </button>
            </div>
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

    <div v-if="props.section === 'all' || props.section === 'invoices'" class="p-4 sm:p-6">
      <h2 class="font-mono text-xs font-extrabold uppercase tracking-wider text-slate-950">
        {{ t("portalExtras.invoicesTitle", { count: invoices.length }) }}
      </h2>
      <p v-if="!invoices.length && !loading" class="mt-2 text-xs text-slate-600">
        {{ t("portalExtras.invoicesEmpty") }}
      </p>
      <ul
        v-else-if="invoices.length"
        class="mt-3 divide-y divide-slate-200 border-y border-slate-300"
      >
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
              {{ formatDate(inv.createdAt) }}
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
