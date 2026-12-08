<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppButton from "../common/AppButton.vue";
import TelemetryStrip, { type TelemetryCell } from "../common/TelemetryStrip.vue";
import ProductCredentialsSection from "./overview/ProductCredentialsSection.vue";
import ProductQuickstartSection from "./overview/ProductQuickstartSection.vue";
import ProductVerifyStrip from "./overview/ProductVerifyStrip.vue";

const props = defineProps<{
  appId: string;
  appType: string;
  priceCents?: number;
  currency?: string;
  activeLicensesCount: number;
  connectorsCount: number;
  publicKey: string;
  apiKeyPreview?: string;
  testApiKeyPreview?: string;
  revealedApiKey?: string;
  sandboxMode?: boolean;
}>();

const emit = defineEmits<{
  copyKey: [];
  goLicenses: [];
  simulated: [msg: string];
  error: [msg: string];
  toast: [msg: string, variant?: "success" | "error"];
  apiKeyRotated: [payload: { mode?: string; apiKey: string; apiKeyPreview: string }];
}>();

const rotatingApiKey = ref(false);
const confirmRotateApiKey = ref(false);
const rotatingTestApiKey = ref(false);
const confirmRotateTestApiKey = ref(false);
const revealedTestApiKey = ref("");
const viewMode = ref<"live" | "test">(props.sandboxMode ? "test" : "live");

const baseOrigin = computed(() =>
  typeof window !== "undefined" && window.location?.origin
    ? window.location.origin
    : "https://api.tertaut.com"
);
const safePublicKey = computed(() => props.publicKey || "<TERTAUT_PUBLIC_KEY_ED25519>");
const activeRevealedKey = computed(() =>
  viewMode.value === "test" ? revealedTestApiKey.value : props.revealedApiKey || ""
);
const displayApiKey = computed(() =>
  viewMode.value === "test"
    ? revealedTestApiKey.value || props.testApiKeyPreview || "tt_test_••••"
    : props.revealedApiKey || props.apiKeyPreview || "tt_live_••••"
);
const envTemplate = computed(
  () =>
    `TERTAUT_BASE_URL=${baseOrigin.value}\nTERTAUT_APP_ID=${props.appId}\nTERTAUT_PUBLIC_KEY=${safePublicKey.value}\nTERTAUT_API_KEY=${activeRevealedKey.value || "<ganti_dengan_api_key_anda>"}`
);

async function copyField(value: string, label: string) {
  if (!value) {
    emit("toast", `${label} belum tersedia`, "error");
    return;
  }
  const ok = await copyText(value);
  emit("toast", ok ? `${label} disalin` : `Gagal menyalin ${label}`, ok ? "success" : "error");
}

async function rotateApiKey(mode: "live" | "test") {
  const isTest = mode === "test";
  const confirmRef = isTest ? confirmRotateTestApiKey : confirmRotateApiKey;
  if (!confirmRef.value) {
    confirmRef.value = true;
    return;
  }
  const busyRef = isTest ? rotatingTestApiKey : rotatingApiKey;
  busyRef.value = true;
  try {
    const url = `/v1/products/${encodeURIComponent(props.appId)}/rotate-api-key${isTest ? "?mode=test" : ""}`;
    const data = await apiJson<{ appId: string; apiKey: string; apiKeyPreview: string }>(url, {
      method: "POST",
    });
    confirmRef.value = false;
    if (isTest) revealedTestApiKey.value = data.apiKey;
    emit("apiKeyRotated", {
      mode: isTest ? "test" : undefined,
      apiKey: data.apiKey,
      apiKeyPreview: data.apiKeyPreview,
    });
    emit("toast", `${isTest ? "Test" : "Live"} API Key baru diterbitkan.`);
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, "Gagal merotasi API Key"), "error");
  } finally {
    busyRef.value = false;
  }
}

const showManualCode = ref(false);
const verifying = ref(false);
const liveSnapshot = ref<any>(null);

async function loadVerifySnapshot(notify = false) {
  verifying.value = true;
  try {
    liveSnapshot.value = await apiJson<any>(
      `/v1/products/${encodeURIComponent(props.appId)}/verify`
    );
    if (notify) emit("toast", "Verifikasi konfigurasi produk berhasil.");
  } catch (e: any) {
    if (notify) emit("error", extractApiError(e?.message, "Gagal memverifikasi setup produk"));
  } finally {
    verifying.value = false;
  }
}

watch(
  () => props.appId,
  () => void loadVerifySnapshot(false)
);
onMounted(() => void loadVerifySnapshot(false));

const verifyResult = computed(() => {
  if (!liveSnapshot.value) return null;
  const s = liveSnapshot.value;
  return {
    ready: Boolean(s?.checks?.readyForCheckout),
    pricesCount: Array.isArray(s?.prices) ? s.prices.length : 0,
    entitlementsCount: Array.isArray(s?.entitlements) ? s.entitlements.length : 0,
    mappingsCount: Array.isArray(s?.mappings) ? s.mappings.length : 0,
    hasPublicKey: Boolean(s?.checks?.hasPublicKey),
  };
});

const aiPrompt = computed(() => {
  const key = activeRevealedKey.value || "<TERTAUT_API_KEY>";
  const modeTag = viewMode.value === "test" ? "MODE TEST" : "MODE LIVE";
  const prices = Array.isArray(liveSnapshot.value?.prices) ? liveSnapshot.value.prices : [];
  const ents = Array.isArray(liveSnapshot.value?.entitlements)
    ? liveSnapshot.value.entitlements
    : [];
  const priceLine = prices.length
    ? prices
        .map((p: any) => `${p.id} (${p.name}: ${formatCurrency(p.amountIdr ?? 0, "IDR")})`)
        .join(", ")
    : "belum ada paket aktif (sync lewat /sync)";
  const entLine = ents.length ? ents.map((e: any) => e.key).join(", ") : "pro_access";

  return [
    `Integrasikan aplikasi ini dengan Tertaut (${baseOrigin.value}) [${modeTag}]:`,
    `1. Env: TERTAUT_BASE_URL=${baseOrigin.value}, TERTAUT_APP_ID=${props.appId}, TERTAUT_PUBLIC_KEY=${safePublicKey.value}, TERTAUT_API_KEY=${key}`,
    `2. Konfigurasi Aktif Saat Ini:`,
    `   - Paket Harga: ${priceLine}`,
    `   - Entitlements: ${entLine}`,
    `3. Auto-Konfigurasi & Verifikasi via API (header x-tertaut-api-key: $TERTAUT_API_KEY):`,
    `   - Verifikasi status: GET ${baseOrigin.value}/v1/products/${props.appId}/verify`,
    `   - Sync paket/entitlement (idempoten): POST ${baseOrigin.value}/v1/products/${props.appId}/sync`,
    `4. Checkout /pay/: ${baseOrigin.value}/pay/?app=${props.appId}${viewMode.value === "test" ? "&test=1" : ""}`,
    `5. Cek hak akses SaaS (backend): GET ${baseOrigin.value}/v1/customers/<email>/entitlements (header x-tertaut-api-key) -> cek key aktif (${entLine}).`,
    `6. Lisensi & Offline Ed25519: pelajari tipe lisensi (node_locked, floating, perpetual_fallback, domain_bound, server_bound, hardware_feature) & SDK di ${baseOrigin.value}/docs.`,
  ].join("\n");
});
</script>

<template>
  <section class="divide-y divide-slate-950 bg-surface">
    <Transition name="wa-fade">
      <div
        v-if="viewMode === 'test'"
        class="flex items-center justify-between gap-2 bg-amber-300 px-4 py-1.5 font-mono text-xs font-extrabold text-slate-950 lg:px-6"
      >
        <span class="flex items-center gap-2">
          <span class="h-2 w-2 bg-slate-950"></span>
          <span>MODE TEST — Transaksi &amp; lisensi hanya simulasi</span>
        </span>
        <span class="hidden uppercase sm:inline">SANDBOX</span>
      </div>
    </Transition>

    <div
      :class="viewMode === 'test' ? 'bg-amber-50' : 'bg-slate-50'"
      class="flex flex-wrap items-center justify-between gap-3 px-4 py-2.5 transition-colors duration-150 lg:px-6"
    >
      <div class="flex flex-wrap items-center gap-3">
        <span class="font-mono text-xs font-extrabold text-slate-950">{{ appId }}</span>
        <div
          class="inline-flex items-center border-2 border-slate-950 bg-surface p-0.5 font-mono text-[11px] font-bold"
        >
          <button
            type="button"
            @click="viewMode = 'live'"
            class="inline-flex min-h-[28px] items-center gap-1.5 px-2.5 uppercase transition-colors duration-150"
            :class="
              viewMode === 'live'
                ? 'bg-slate-950 text-white'
                : 'text-slate-600 hover:text-slate-950'
            "
          >
            <span v-if="viewMode === 'live'" class="h-1.5 w-1.5 bg-emerald-400"></span>
            <span>LIVE</span>
          </button>
          <button
            type="button"
            @click="viewMode = 'test'"
            class="inline-flex min-h-[28px] items-center gap-1.5 px-2.5 uppercase transition-colors duration-150"
            :class="
              viewMode === 'test'
                ? 'bg-amber-400 text-slate-950'
                : 'text-slate-600 hover:text-slate-950'
            "
          >
            <span v-if="viewMode === 'test'" class="h-1.5 w-1.5 bg-slate-950"></span>
            <span>TEST</span>
          </button>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-3">
        <a
          :href="
            viewMode === 'test'
              ? `/pay/?app=${encodeURIComponent(appId)}&test=1`
              : `/pay/?app=${encodeURIComponent(appId)}`
          "
          target="_blank"
          class="inline-flex min-h-[32px] items-center gap-1.5 text-xs font-bold text-slate-950 underline decoration-amber-500 decoration-2 underline-offset-4 transition hover:text-amber-700"
        >
          <span>{{ viewMode === "test" ? "Checkout Test" : "Checkout" }}</span>
          <AppIcon name="arrow-right" :size="13" />
        </a>
      </div>
    </div>

    <TelemetryStrip
      :items="
        [
          {
            id: 'licenses',
            idx: '01',
            icon: 'key',
            label: 'Lisensi Aktif',
            value: String(activeLicensesCount),
          },
          {
            id: 'price',
            idx: '02',
            icon: 'receipt',
            label: 'Harga Default',
            value: formatCurrency(priceCents ?? 299000, currency || 'IDR'),
          },
          {
            id: 'connectors',
            idx: '03',
            icon: 'plug',
            label: 'Konektor Aktif',
            value: String(connectorsCount),
          },
          {
            id: 'offline',
            idx: '04',
            icon: 'shield',
            label: 'Verifikasi Offline',
            value: '<1 ms',
            valueClass: 'text-emerald-700',
          },
        ] satisfies TelemetryCell[]
      "
    />

    <div class="space-y-6 bg-slate-100/60 p-4 lg:p-6">
      <ProductVerifyStrip
        :appId="appId"
        :aiPrompt="aiPrompt"
        :verifying="verifying"
        :verifyResult="verifyResult"
        @copyPrompt="copyField(aiPrompt, 'Prompt AI')"
        @verify="loadVerifySnapshot(true)"
      />

      <ProductCredentialsSection
        :appId="appId"
        :publicKey="publicKey"
        :viewMode="viewMode"
        :displayApiKey="displayApiKey"
        :activeRevealedKey="activeRevealedKey"
        :confirmRotateApiKey="confirmRotateApiKey"
        :confirmRotateTestApiKey="confirmRotateTestApiKey"
        :rotatingApiKey="rotatingApiKey"
        :rotatingTestApiKey="rotatingTestApiKey"
        @copyEnv="copyField(envTemplate, 'Template .env')"
        @copyPrompt="copyField(aiPrompt, 'Prompt AI')"
        @copyAppId="copyField(appId, 'App ID')"
        @copyPubKey="emit('copyKey')"
        @copyApiKey="copyField(activeRevealedKey, 'S2S API Key')"
        @rotateLive="rotateApiKey('live')"
        @cancelRotateLive="confirmRotateApiKey = false"
        @rotateTest="rotateApiKey('test')"
        @cancelRotateTest="confirmRotateTestApiKey = false"
      />

      <div class="border-2 border-slate-950 bg-surface">
        <button
          type="button"
          @click="showManualCode = !showManualCode"
          class="flex w-full items-center justify-between px-4 py-2.5 font-mono text-xs font-bold text-slate-800 hover:bg-slate-50"
        >
          <span>{{
            showManualCode
              ? "Sembunyikan Contoh Kode Manual"
              : "Lihat Contoh Kode Manual (cURL / SDK)"
          }}</span>
          <span class="text-slate-500">{{ showManualCode ? "−" : "+" }}</span>
        </button>
        <div v-if="showManualCode" class="border-t-2 border-slate-950">
          <ProductQuickstartSection
            :origin="baseOrigin"
            :appId="appId"
            :pubKey="safePublicKey"
            :apiKey="activeRevealedKey || '<TERTAUT_API_KEY>'"
            @copy="copyField"
          />
        </div>
      </div>
    </div>
  </section>
</template>
