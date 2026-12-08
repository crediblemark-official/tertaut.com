<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { copyText } from "../lib/api";
import { buildDocSnippet, DOC_ENDPOINTS, DOC_TABS, type DocTab } from "../lib/docsSnippets";
import AppIcon from "./AppIcon.vue";
import AppBadge from "./common/AppBadge.vue";
import AppButton from "./common/AppButton.vue";
import AppInput from "./common/AppInput.vue";

const appIdInput = ref("app_studio_pro");
const publicKeyInput = ref("");
const baseUrlInput = ref("https://api.tertaut.id");
const activeLang = ref<DocTab["id"]>("ts");
const copiedLabel = ref("");
let copyTimer: ReturnType<typeof setTimeout> | null = null;

onMounted(() => {
  if (typeof window !== "undefined" && window.location?.origin) {
    baseUrlInput.value = window.location.origin;
  }
});

const activeTabMeta = computed(
  () => DOC_TABS.find((t) => t.id === activeLang.value) || DOC_TABS[0]
);
const resolvedBase = computed(
  () => baseUrlInput.value.trim().replace(/\/$/, "") || "https://api.tertaut.id"
);
const codeSnippet = computed(() =>
  buildDocSnippet(
    activeLang.value,
    resolvedBase.value,
    appIdInput.value.trim() || "app_studio_pro",
    publicKeyInput.value.trim() || "<TERTAUT_PUBLIC_KEY_ED25519>"
  )
);

async function handleCopy(text: string, label: string) {
  const ok = await copyText(text);
  copiedLabel.value = ok ? `${label} disalin ke clipboard.` : `Gagal menyalin ${label}.`;
  if (copyTimer) clearTimeout(copyTimer);
  copyTimer = setTimeout(() => (copiedLabel.value = ""), 2500);
}
</script>

<template>
  <section class="w-full px-0 sm:px-6 lg:px-8">
    <div class="wa-rail divide-y divide-slate-200 bg-surface">
      <!-- Hero -->
      <div class="flex flex-col justify-between gap-6 px-4 py-10 sm:px-6 lg:flex-row lg:items-end">
        <div class="max-w-2xl space-y-3">
          <AppBadge tone="warning">DOKUMENTASI &amp; QUICKSTART v1</AppBadge>
          <h1 class="text-3xl font-extrabold tracking-tight text-slate-950 sm:text-4xl">
            Panduan Integrasi &amp; Quickstart Developer
          </h1>
          <p class="text-sm leading-relaxed text-slate-600 sm:text-base">
            Aktivasi online sekali, verifikasi Ed25519 offline
            <strong class="font-semibold text-slate-950">&lt;1 ms</strong> di perangkat pengguna.
          </p>
        </div>
        <div class="flex flex-wrap gap-3">
          <a href="/dashboard/products">
            <AppButton>
              <span>Dashboard</span>
              <AppIcon name="arrow-right" :size="14" />
            </AppButton>
          </a>
          <a href="/tools/">
            <AppButton variant="secondary">Dev Tools</AppButton>
          </a>
        </div>
      </div>

      <!-- 3 Credentials Matrix (Hairline Grid) -->
      <div class="px-4 py-8 sm:px-6">
        <h2 class="mb-4 font-mono text-xs font-bold uppercase tracking-wider text-slate-600">
          1. Pahami 3 Kredensial Produk
        </h2>
        <div
          class="grid grid-cols-1 divide-y divide-slate-200 border-y border-slate-200 md:grid-cols-3 md:divide-x md:divide-y-0 md:rounded-lg md:border"
        >
          <div class="space-y-2 p-5">
            <div class="flex items-center justify-between gap-2">
              <span class="text-sm font-bold text-slate-950">App ID</span>
              <AppBadge tone="neutral">PUBLIK</AppBadge>
            </div>
            <code class="block font-mono text-xs text-slate-700">TERTAUT_APP_ID</code>
            <p class="text-xs leading-relaxed text-slate-600">
              Pengenal unik produk untuk <code class="font-mono">/v1/licenses/activate</code> dan
              Hosted Checkout (<code class="font-mono">/pay/?app=...</code>).
            </p>
          </div>
          <div class="space-y-2 p-5">
            <div class="flex items-center justify-between gap-2">
              <span class="text-sm font-bold text-slate-950">Ed25519 Public Key</span>
              <AppBadge tone="success">OFFLINE</AppBadge>
            </div>
            <code class="block font-mono text-xs text-slate-700">TERTAUT_PUBLIC_KEY</code>
            <p class="text-xs leading-relaxed text-slate-600">
              Kunci publik kriptografi yang ditanam di binary aplikasi untuk memvalidasi lease
              secara offline.
            </p>
          </div>
          <div class="space-y-2 p-5">
            <div class="flex items-center justify-between gap-2">
              <span class="text-sm font-bold text-slate-950">S2S Secret API Key</span>
              <AppBadge tone="warning">RAHASIA</AppBadge>
            </div>
            <code class="block font-mono text-xs text-slate-700">TERTAUT_API_KEY</code>
            <p class="text-xs leading-relaxed text-slate-600">
              Bearer token khusus backend S2S. Jangan pernah menanam secret ini di aplikasi client.
            </p>
          </div>
        </div>
      </div>

      <!-- Interactive Quickstart Playground -->
      <div class="space-y-4 px-4 py-8 sm:px-6">
        <div class="flex flex-wrap items-end justify-between gap-3">
          <div>
            <h2 class="font-mono text-xs font-bold uppercase tracking-wider text-slate-600">
              2. Interactive Quickstart &amp; Snippet SDK
            </h2>
            <p class="mt-1 text-xs text-slate-600">
              Tempel App ID &amp; Public Key dari Dashboard untuk menyalin kode siap pakai.
            </p>
          </div>
          <AppButton
            variant="accent"
            size="sm"
            @click="handleCopy(codeSnippet, `Snippet ${activeTabMeta.label}`)"
          >
            Salin
          </AppButton>
        </div>

        <div class="grid grid-cols-1 gap-3 md:grid-cols-3">
          <AppInput v-model="baseUrlInput" label="Base URL Server" mono />
          <AppInput v-model="appIdInput" label="App ID" placeholder="app_studio_pro" mono />
          <AppInput
            v-model="publicKeyInput"
            label="Ed25519 Public Key (Opsional)"
            placeholder="Base64 public key"
            mono
          />
        </div>

        <div class="flex snap-x snap-mandatory gap-1.5 overflow-x-auto pb-1">
          <AppButton
            v-for="tab in DOC_TABS"
            :key="tab.id"
            :variant="activeLang === tab.id ? 'accent' : 'secondary'"
            size="sm"
            class="shrink-0 snap-start"
            @click="activeLang = tab.id"
          >
            {{ tab.label }}
          </AppButton>
        </div>

        <div class="overflow-hidden rounded-lg border border-slate-800 bg-slate-950">
          <div
            class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800 px-4 py-2 font-mono text-[11px] text-slate-300"
          >
            <span>{{ activeTabMeta.filename }}</span>
            <span class="text-amber-400">{{ activeTabMeta.install }}</span>
          </div>
          <pre
            class="overflow-x-auto p-4 font-mono text-xs leading-relaxed text-slate-100"
          ><code>{{ codeSnippet }}</code></pre>
        </div>

        <p
          v-if="copiedLabel"
          role="status"
          class="rounded-lg border border-emerald-200 bg-emerald-50 px-3 py-2 text-xs font-semibold text-emerald-800"
        >
          {{ copiedLabel }}
        </p>
      </div>

      <!-- Endpoint Reference -->
      <div class="space-y-3 px-4 py-8 sm:px-6">
        <h2 class="font-mono text-xs font-bold uppercase tracking-wider text-slate-600">
          3. Referensi Endpoint Utama (API v1)
        </h2>
        <div class="overflow-x-auto border-y border-slate-200 sm:rounded-lg sm:border">
          <table class="w-full border-collapse text-left text-xs">
            <thead>
              <tr
                class="border-b border-slate-200 bg-slate-50 font-mono text-[11px] uppercase text-slate-600"
              >
                <th class="px-4 py-3">Method &amp; Path</th>
                <th class="px-4 py-3">Autentikasi</th>
                <th class="px-4 py-3">Kegunaan</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-200">
              <tr v-for="ep in DOC_ENDPOINTS" :key="ep.path" class="hover:bg-slate-50">
                <td class="whitespace-nowrap px-4 py-3 font-mono font-semibold text-slate-950">
                  <AppBadge variant="signal" tone="warning" class="mr-2">{{ ep.method }}</AppBadge>
                  <span>{{ ep.path }}</span>
                </td>
                <td class="whitespace-nowrap px-4 py-3 font-mono text-[11px] text-slate-700">
                  {{ ep.auth }}
                </td>
                <td class="px-4 py-3 text-slate-600">{{ ep.desc }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>
    </div>
  </section>
</template>
