<script setup lang="ts">
import { onMounted, ref } from "vue";
import { apiJson, copyText, formatCurrency } from "../lib/api";
import { useI18n } from "../composables/useI18n";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";

const { locale, t } = useI18n();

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
  if (hadError) {
    loadError.value = t("portalExtras.loadError");
  }
  emit("loaded", {
    releases: releases.value.length,
    invoices: invoices.value.length,
  });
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

function escapeHtml(raw: string): string {
  return raw
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

function downloadReceipt(inv: PortalInvoice) {
  const issuer = escapeHtml(props.brandName || "Tertaut");
  const title = escapeHtml(t("portalExtras.receiptTitle"));
  const dateText = escapeHtml(
    new Date(inv.createdAt).toLocaleString(locale.value === "en" ? "en-US" : "id-ID")
  );
  const rows = [
    [t("portalExtras.receiptId"), inv.id],
    [t("portalExtras.receiptItem"), inv.title],
    [t("portalExtras.receiptRef"), inv.reference || "-"],
    [t("portalExtras.receiptCustomer"), props.email || "-"],
    [t("portalExtras.receiptProvider"), inv.provider],
    [t("portalExtras.receiptStatus"), inv.status.toUpperCase()],
    [t("portalExtras.receiptDate"), dateText],
  ]
    .map(
      ([label, val]) => `<tr><th>${escapeHtml(label)}</th><td>${escapeHtml(String(val))}</td></tr>`
    )
    .join("");

  const html = `<!doctype html>
<html lang="${locale.value === "en" ? "en" : "id"}">
<head>
  <meta charset="utf-8" />
  <title>${title} — ${escapeHtml(inv.id)}</title>
  <style>
    * { box-sizing: border-box; }
    body { margin: 0; padding: 32px 16px; background: #f8f9fb; color: #020617; font-family: ui-sans-serif, system-ui, -apple-system, sans-serif; }
    .card { max-width: 620px; margin: 0 auto; background: #ffffff; border: 2px solid #020617; box-shadow: 4px 4px 0 #020617; }
    .head { display: flex; justify-content: space-between; align-items: center; gap: 16px; padding: 20px 24px; border-bottom: 2px solid #020617; background: #fef3c7; }
    .brand { font-family: ui-monospace, monospace; font-size: 12px; font-weight: 800; letter-spacing: 0.08em; text-transform: uppercase; color: #b45309; }
    h1 { margin: 4px 0 0; font-size: 20px; font-weight: 800; }
    .amount { text-align: right; font-family: ui-monospace, monospace; font-size: 20px; font-weight: 800; }
    table { width: 100%; border-collapse: collapse; }
    th, td { padding: 12px 24px; border-bottom: 1px solid #e2e8f0; text-align: left; font-size: 13px; }
    th { width: 40%; color: #475569; font-weight: 600; }
    td { font-family: ui-monospace, monospace; color: #020617; word-break: break-word; }
    .foot { display: flex; justify-content: space-between; align-items: center; padding: 16px 24px; background: #f8fafc; font-size: 12px; color: #64748b; }
    .btn { border: 2px solid #020617; background: #020617; color: #ffffff; padding: 8px 14px; font-size: 12px; font-weight: 700; cursor: pointer; }
    @media print { body { background: #fff; padding: 0; } .card { box-shadow: none; } .btn { display: none; } }
  </style>
</head>
<body>
  <div class="card">
    <div class="head">
      <div>
        <div class="brand">${issuer}</div>
        <h1>${title}</h1>
      </div>
      <div class="amount">${escapeHtml(formatCurrency(inv.amount, inv.currency))}</div>
    </div>
    <table>${rows}</table>
    <div class="foot">
      <span>${issuer} · Self-Service Portal</span>
      <button class="btn" onclick="window.print()">${escapeHtml(t("portalExtras.receiptPrintBtn"))}</button>
    </div>
  </div>
</body>
</html>`;

  const blob = new Blob([html], { type: "text/html;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = `receipt-${inv.id}.html`;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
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

    <!-- Releases -->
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
                class="font-mono text-[11px] font-bold text-amber-700 underline hover:text-amber-800"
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

    <!-- Invoices / Transaction History -->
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
