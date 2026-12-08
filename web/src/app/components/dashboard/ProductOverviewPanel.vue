<script setup lang="ts">
import { computed, ref } from "vue";
import { apiJson, copyText, extractApiError, formatCurrency } from "../../lib/api";
import AppIcon from "../AppIcon.vue";
import AppButton from "../common/AppButton.vue";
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
    : "https://api.tertaut.id"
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
    <div class="flex flex-wrap items-center justify-between gap-3 bg-slate-50 px-4 py-2.5 lg:px-6">
      <div class="flex flex-wrap items-center gap-3">
        <span class="font-mono text-xs font-extrabold text-slate-950">{{ appId }}</span>
        <div
          class="inline-flex border-[1.5px] border-slate-950 bg-surface font-mono text-[10px] font-bold"
        >
          <button
            type="button"
            @click="viewMode = 'live'"
            class="min-h-[30px] border-r border-slate-950 px-2.5 transition"
            :class="
              viewMode === 'live'
                ? 'bg-emerald-500 text-slate-950'
                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-950'
            "
          >
            LIVE
          </button>
          <button
            type="button"
            @click="viewMode = 'test'"
            class="min-h-[30px] px-2.5 transition"
            :class="
              viewMode === 'test'
                ? 'bg-amber-400 text-slate-950'
                : 'text-slate-600 hover:bg-slate-100 hover:text-slate-950'
            "
          >
            MODE TEST
          </button>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <AppButton
          v-if="viewMode === 'test'"
          variant="secondary"
          size="sm"
          :loading="simulating"
          @click="simulatePurchase"
        >
          <AppIcon name="zap" :size="13" />
          <span>Simulasi</span>
        </AppButton>
        <a
          :href="
            viewMode === 'test'
              ? `/pay/?app=${encodeURIComponent(appId)}&test=1`
              : `/pay/?app=${encodeURIComponent(appId)}`
          "
          target="_blank"
        >
          <AppButton variant="accent" size="sm">
            <span>{{ viewMode === "test" ? "Checkout Test" : "Checkout" }}</span>
            <AppIcon name="arrow-right" :size="13" />
          </AppButton>
        </a>
      </div>
    </div>

    <div
      class="flex snap-x snap-mandatory overflow-x-auto divide-x divide-slate-200 lg:grid lg:grid-cols-4 lg:overflow-visible"
    >
      <div class="min-w-[56%] shrink-0 snap-start p-4 sm:min-w-[40%] lg:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          Lisensi Aktif
        </div>
        <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ activeLicensesCount }}
        </div>
        <div class="mt-1 text-xs text-emerald-700">Siap verifikasi Ed25519</div>
      </div>
      <div class="min-w-[56%] shrink-0 snap-start p-4 sm:min-w-[40%] lg:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          Harga Default
        </div>
        <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ formatCurrency(priceCents ?? 299000, currency || "IDR") }}
        </div>
        <div class="mt-1 font-mono text-xs text-slate-600">{{ appType }}</div>
      </div>
      <div class="min-w-[56%] shrink-0 snap-start p-4 sm:min-w-[40%] lg:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          Konektor Aktif
        </div>
        <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-slate-950">
          {{ connectorsCount }}
        </div>
        <div class="mt-1 text-xs text-slate-600">Gateway Lokal &amp; Global</div>
      </div>
      <div class="min-w-[56%] shrink-0 snap-start p-4 sm:min-w-[40%] lg:min-w-0 lg:p-5">
        <div class="font-mono text-[11px] font-bold uppercase tracking-wider text-slate-600">
          Verifikasi Offline
        </div>
        <div class="mt-1.5 font-mono text-2xl font-extrabold tabular-nums text-emerald-700">
          &lt;1 ms
        </div>
        <div class="mt-1 text-xs text-slate-600">Ed25519 Signed Lease</div>
      </div>
    </div>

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
  </section>
</template>
