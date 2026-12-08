<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppButton from "../common/AppButton.vue";
import TelemetryStrip, { type TelemetryCell } from "../common/TelemetryStrip.vue";
import ProductCredentialsSection from "./overview/ProductCredentialsSection.vue";
import ProductQuickstartSection from "./overview/ProductQuickstartSection.vue";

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

const simulating = ref(false);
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
    emit("simulated", `Simulasi Test Mode sukses: ${data.licenseKey || "lisensi terbit"}`);
  } catch (e: any) {
    emit("error", extractApiError(e?.message, "Gagal menjalankan simulasi"));
  } finally {
    simulating.value = false;
  }
}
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
        <Transition name="wa-fade">
          <button
            v-if="viewMode === 'test'"
            type="button"
            :disabled="simulating"
            @click="simulatePurchase"
            class="inline-flex min-h-[32px] items-center gap-1.5 border-2 border-slate-950 bg-amber-400 px-3 text-xs font-bold text-slate-950 wa-btn-neo transition hover:bg-amber-300 disabled:opacity-50"
          >
            <AppIcon name="zap" :size="13" />
            <span>{{ simulating ? "Memproses..." : "Simulasi" }}</span>
          </button>
        </Transition>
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
            sub: '// Siap verifikasi Ed25519',
            subClass: 'text-emerald-700',
          },
          {
            id: 'price',
            idx: '02',
            icon: 'receipt',
            label: 'Harga Default',
            value: formatCurrency(priceCents ?? 299000, currency || 'IDR'),
            sub: `// ${appType}`,
          },
          {
            id: 'connectors',
            idx: '03',
            icon: 'plug',
            label: 'Konektor Aktif',
            value: String(connectorsCount),
            sub: '// Gateway Lokal & Global',
          },
          {
            id: 'offline',
            idx: '04',
            icon: 'shield',
            label: 'Verifikasi Offline',
            value: '<1 ms',
            valueClass: 'text-emerald-700',
            sub: '// Ed25519 Signed Lease',
          },
        ] satisfies TelemetryCell[]
      "
    />

    <div class="space-y-6 bg-slate-100/60 p-4 lg:p-6">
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
        @copyAppId="copyField(appId, 'App ID')"
        @copyPubKey="emit('copyKey')"
        @copyApiKey="copyField(activeRevealedKey, 'S2S API Key')"
        @rotateLive="rotateApiKey('live')"
        @cancelRotateLive="confirmRotateApiKey = false"
        @rotateTest="rotateApiKey('test')"
        @cancelRotateTest="confirmRotateTestApiKey = false"
      />

      <ProductQuickstartSection
        :origin="baseOrigin"
        :appId="appId"
        :pubKey="safePublicKey"
        :apiKey="activeRevealedKey || '<TERTAUT_API_KEY>'"
        @copy="copyField"
      />
    </div>
  </section>
</template>
