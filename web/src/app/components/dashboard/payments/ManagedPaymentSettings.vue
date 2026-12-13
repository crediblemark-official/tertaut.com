<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { apiJson, copyText, extractApiError } from "../../../lib/api";
import { useI18n } from "../../../composables/useI18n";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";
import ProductSubTabBar from "../shell/ProductSubTabBar.vue";

const props = defineProps<{
  account: any | null;
  deliveries: any[];
  viewMode: "live" | "test";
  initialTab?: "api" | "webhooks" | "settings";
}>();

const emit = defineEmits<{
  close: [];
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();

const { t } = useI18n();
const setupTab = ref<"api" | "webhooks" | "settings">(props.initialTab || "api");
const revealedApiKey = ref("");
const revealedWebhookSecret = ref("");
const revealedWebhookToken = ref("");
const savingSettings = ref(false);
const testingWebhook = ref(false);
const webhookUrl = ref(props.account?.webhookUrl || "");
const defaultSuccessUrl = ref(props.account?.successReturnUrl || "");
const defaultCancelUrl = ref(props.account?.cancelReturnUrl || "");

watch(
  () => props.initialTab,
  (val) => {
    if (val) setupTab.value = val;
  }
);

watch(
  () => props.account,
  (acct) => {
    if (!acct) return;
    webhookUrl.value = acct.webhookUrl || "";
    defaultSuccessUrl.value = acct.successReturnUrl || "";
    defaultCancelUrl.value = acct.cancelReturnUrl || "";
  },
  { immediate: true }
);

watch(
  () => props.viewMode,
  () => {
    revealedApiKey.value = "";
  }
);

const activeKeyDisplay = computed(() => {
  if (revealedApiKey.value) return revealedApiKey.value;
  return props.viewMode === "test"
    ? props.account?.testApiKeyPreview || "mp_test_••••"
    : props.account?.liveApiKeyPreview || "mp_live_••••";
});

async function copyValue(val: string, label: string) {
  await copyText(val);
  emit("toast", t("managedPayment.copied", { label }), "success");
}

async function rotateKey(kind: "live" | "test" | "webhook" | "webhook_token") {
  try {
    const res = await apiJson<any>("/v1/managed-payment/rotate-key", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ kind }),
    });
    if (kind === "webhook") revealedWebhookSecret.value = res.key;
    else if (kind === "webhook_token") revealedWebhookToken.value = res.key;
    else revealedApiKey.value = res.key;
    emit("refresh");
    emit("toast", t("managedPayment.keyRotated"), "success");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("managedPayment.keyRotateError")), "error");
  }
}

async function saveAccountSettings() {
  savingSettings.value = true;
  try {
    await apiJson("/v1/managed-payment/account", {
      method: "PATCH",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        webhookUrl: webhookUrl.value.trim(),
        successReturnUrl: defaultSuccessUrl.value.trim(),
        cancelReturnUrl: defaultCancelUrl.value.trim(),
      }),
    });
    emit("toast", t("managedPayment.settingsSaved"), "success");
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("managedPayment.settingsSaveError")), "error");
  } finally {
    savingSettings.value = false;
  }
}

async function sendTestWebhook() {
  testingWebhook.value = true;
  try {
    const res = await apiJson<any>("/v1/managed-payment/webhook-test", { method: "POST" });
    emit(
      "toast",
      res.status === "DELIVERED"
        ? t("managedPayment.webhookTestOk", { code: res.responseCode })
        : t("managedPayment.webhookTestFail", { err: res.lastError || "error" }),
      res.status === "DELIVERED" ? "success" : "error"
    );
    emit("refresh");
  } catch (e: any) {
    emit("toast", extractApiError(e?.message, t("managedPayment.webhookTestError")), "error");
  } finally {
    testingWebhook.value = false;
  }
}
</script>

<template>
  <section
    id="managed-payment-settings"
    :aria-label="t('managedPayment.settingsTitle')"
    class="bg-surface"
  >
    <header
      class="flex shrink-0 items-center justify-between gap-3 border-b-2 border-slate-950 bg-slate-100 px-4 py-3 lg:px-6"
    >
      <h2 class="font-mono text-xs font-extrabold uppercase text-slate-950">
        {{ t("managedPayment.settingsTitle") }}
      </h2>
      <AppButton variant="secondary" size="sm" @click="emit('close')">{{
        t("managedPayment.close")
      }}</AppButton>
    </header>
    <div class="min-h-0 flex-1 divide-y-2 divide-slate-950 overflow-y-auto">
      <ProductSubTabBar
        compact
        :tabs="[
          { id: 'api', label: t('managedPayment.tabApi'), icon: 'terminal' },
          { id: 'webhooks', label: t('managedPayment.tabWebhooks'), icon: 'plug' },
          { id: 'settings', label: t('managedPayment.tabReturnUrls'), icon: 'settings' },
        ]"
        :activeId="setupTab"
        @select="(id) => (setupTab = id as 'api' | 'webhooks' | 'settings')"
      />

      <div v-if="setupTab === 'api'" class="space-y-4 p-5 text-xs">
        <div class="space-y-2">
          <span
            class="block font-mono text-[11px] font-bold uppercase tracking-wider text-slate-900"
          >
            {{ t("managedPayment.apiKeyLabel", { mode: viewMode === "test" ? "TEST" : "LIVE" }) }}
          </span>
          <div class="flex items-center gap-2 border-2 border-slate-950 bg-slate-50 px-3 py-2">
            <code class="min-w-0 flex-1 truncate font-mono font-semibold text-slate-950">{{
              activeKeyDisplay
            }}</code>
            <AppButton
              size="sm"
              variant="secondary"
              @click="copyValue(activeKeyDisplay, 'API Key')"
              >{{ t("managedPayment.copy") }}</AppButton
            >
            <AppButton
              size="sm"
              variant="secondary"
              @click="rotateKey(viewMode === 'test' ? 'test' : 'live')"
              >{{ t("managedPayment.rotate") }}</AppButton
            >
          </div>
        </div>
        <a
          href="/docs/guide/checkout-and-billing/#managed-payment-api"
          target="_blank"
          rel="noopener noreferrer"
          class="inline-flex min-h-[36px] items-center font-mono text-xs font-bold text-slate-900 underline decoration-amber-500 decoration-2 underline-offset-4"
        >
          {{ t("managedPayment.apiGuide") }}
        </a>
      </div>

      <div v-else-if="setupTab === 'webhooks'" class="space-y-4 p-5 text-xs">
        <AppInput
          id="mp-wh-url"
          v-model="webhookUrl"
          :label="t('managedPayment.webhookUrlLabel')"
          placeholder="https://api.kamu.com/webhooks/tertaut"
          mono
        />
        <div class="flex flex-wrap gap-2">
          <AppButton variant="accent" :loading="savingSettings" @click="saveAccountSettings">{{
            t("managedPayment.saveUrl")
          }}</AppButton>
          <AppButton variant="secondary" :loading="testingWebhook" @click="sendTestWebhook">{{
            t("managedPayment.sendTestWebhook")
          }}</AppButton>
        </div>
        <div class="grid grid-cols-1 gap-3 border-t-2 border-slate-200 pt-3 sm:grid-cols-2">
          <div class="space-y-1">
            <span class="block font-mono text-[11px] font-bold uppercase text-slate-900">{{
              t("managedPayment.webhookSecretLabel")
            }}</span>
            <div
              v-if="!account?.webhookUrl"
              class="border-2 border-dashed border-slate-400 bg-slate-50 px-3 py-2 text-slate-600"
            >
              {{ t("managedPayment.saveUrlFirstSecret") }}
            </div>
            <div
              v-else
              class="flex min-h-[40px] items-center gap-2 border-2 border-slate-950 bg-slate-50 px-2.5 font-mono"
            >
              <span class="min-w-0 flex-1 truncate">{{
                revealedWebhookSecret || account?.webhookSecretPreview || "whsec_••••"
              }}</span>
              <AppButton
                v-if="revealedWebhookSecret"
                size="sm"
                variant="secondary"
                @click="copyValue(revealedWebhookSecret, 'Webhook Secret')"
                >{{ t("managedPayment.copy") }}</AppButton
              >
              <AppButton size="sm" variant="secondary" @click="rotateKey('webhook')">{{
                t("managedPayment.rotate")
              }}</AppButton>
            </div>
          </div>
          <div class="space-y-1">
            <span class="block font-mono text-[11px] font-bold uppercase text-slate-900">{{
              t("managedPayment.webhookTokenLabel")
            }}</span>
            <div
              v-if="!account?.webhookUrl"
              class="border-2 border-dashed border-slate-400 bg-slate-50 px-3 py-2 text-slate-600"
            >
              {{ t("managedPayment.saveUrlFirstToken") }}
            </div>
            <div
              v-else
              class="flex min-h-[40px] items-center gap-2 border-2 border-slate-950 bg-slate-50 px-2.5 font-mono"
            >
              <span class="min-w-0 flex-1 truncate">{{
                revealedWebhookToken || account?.webhookTokenPreview || "whtok_••••"
              }}</span>
              <AppButton
                v-if="revealedWebhookToken"
                size="sm"
                variant="secondary"
                @click="copyValue(revealedWebhookToken, 'Webhook Token')"
                >{{ t("managedPayment.copy") }}</AppButton
              >
              <AppButton size="sm" variant="secondary" @click="rotateKey('webhook_token')">{{
                t("managedPayment.rotate")
              }}</AppButton>
            </div>
          </div>
        </div>
        <div v-if="deliveries.length" class="border-t-2 border-slate-200 pt-3">
          <div class="mb-2 font-mono text-[11px] font-bold uppercase text-slate-700">
            {{ t("managedPayment.deliveryLogs") }}
          </div>
          <div class="max-h-40 divide-y divide-slate-200 overflow-y-auto border-2 border-slate-950">
            <div
              v-for="d in deliveries"
              :key="d.id"
              class="flex items-center justify-between gap-2 px-3 py-2"
            >
              <span class="truncate font-mono">{{ d.eventType }} · {{ d.targetUrl }}</span>
              <AppBadge :tone="d.status === 'DELIVERED' ? 'success' : 'danger'">{{
                d.status
              }}</AppBadge>
            </div>
          </div>
        </div>
      </div>

      <div v-else class="space-y-4 p-5 text-xs">
        <AppInput
          id="mp-success-url"
          v-model="defaultSuccessUrl"
          :label="t('managedPayment.defaultSuccessUrl')"
          placeholder="https://app.kamu.com/payment/success"
          mono
        />
        <AppInput
          id="mp-cancel-url"
          v-model="defaultCancelUrl"
          :label="t('managedPayment.defaultCancelUrl')"
          placeholder="https://app.kamu.com/payment/cancel"
          mono
        />
        <AppButton variant="accent" :loading="savingSettings" @click="saveAccountSettings">{{
          t("managedPayment.saveSettings")
        }}</AppButton>
      </div>
    </div>
  </section>
</template>
