<script setup lang="ts">
import { useI18n } from "../../composables/useI18n";
import { useProductOverview } from "../../composables/useProductOverview";
import { formatCurrency } from "../../lib/api";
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
  publicKey: string;
  apiKeyPreview?: string;
  testApiKeyPreview?: string;
  revealedApiKey?: string;
  sandboxMode?: boolean;
  viewMode?: "live" | "test";
}>();

const { t } = useI18n();
const emit = defineEmits<{
  copyKey: [];
  goLicenses: [];
  simulated: [msg: string];
  error: [msg: string];
  toast: [msg: string, variant?: "success" | "error"];
  apiKeyRotated: [payload: { mode?: string; apiKey: string; apiKeyPreview: string }];
}>();

const {
  rotatingApiKey,
  confirmRotateApiKey,
  rotatingTestApiKey,
  confirmRotateTestApiKey,
  showManualCode,
  verifying,
  viewMode,
  baseOrigin,
  safePublicKey,
  activeRevealedKey,
  displayApiKey,
  envTemplate,
  copyField,
  rotateApiKey,
  loadVerifySnapshot,
  verifyResult,
  aiPrompt,
} = useProductOverview(props, emit);
</script>

<template>
  <section class="divide-y divide-slate-950 bg-surface">
    <div
      :class="viewMode === 'test' ? 'bg-amber-50' : 'bg-slate-50'"
      class="flex flex-nowrap items-center justify-between gap-3 overflow-x-auto whitespace-nowrap px-4 py-2.5 transition-colors duration-150 lg:px-6"
    >
      <div class="flex shrink-0 items-center gap-3">
        <span class="font-mono text-xs font-extrabold text-slate-950">{{ appId }}</span>
        <span
          class="border border-slate-950 px-2 py-0.5 font-mono text-[10px] font-extrabold uppercase"
          :class="
            viewMode === 'test' ? 'bg-amber-300 text-slate-950' : 'bg-emerald-200 text-slate-950'
          "
        >
          {{ viewMode === "test" ? "TEST" : "LIVE" }}
        </span>
      </div>

      <div class="flex shrink-0 items-center gap-3">
        <a
          :href="
            viewMode === 'test'
              ? `/pay/?app=${encodeURIComponent(appId)}&test=1`
              : `/pay/?app=${encodeURIComponent(appId)}`
          "
          target="_blank"
          class="inline-flex min-h-[32px] items-center gap-1.5 text-xs font-bold text-slate-950 underline decoration-amber-500 decoration-2 underline-offset-4 transition hover:text-amber-700"
        >
          <span>{{
            viewMode === "test" ? t("productOverview.checkoutTest") : t("productOverview.checkout")
          }}</span>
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
            label: t('productOverview.activeLicenses'),
            value: String(activeLicensesCount),
          },
          {
            id: 'price',
            idx: '02',
            icon: 'receipt',
            label: t('productOverview.defaultPrice'),
            value: formatCurrency(priceCents ?? 299000, currency || 'IDR'),
          },
          {
            id: 'mode',
            idx: '03',
            icon: 'zap',
            label: t('productOverview.environment'),
            value: viewMode === 'test' ? 'TEST' : 'LIVE',
            valueClass: viewMode === 'test' ? 'text-amber-700' : 'text-emerald-700',
          },
          {
            id: 'offline',
            idx: '04',
            icon: 'shield',
            label: t('productOverview.offlineVerify'),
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
            showManualCode ? t("productOverview.hideManual") : t("productOverview.showManual")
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
