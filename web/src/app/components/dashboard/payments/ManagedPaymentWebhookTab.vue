<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import AppInput from "../../common/AppInput.vue";

defineProps<{
  account: any | null;
  deliveries: any[];
  webhookUrl: string;
  revealedWebhookSecret: string;
  revealedWebhookToken: string;
  savingSettings: boolean;
  testingWebhook: boolean;
}>();

const emit = defineEmits<{
  "update:webhookUrl": [val: string];
  save: [];
  testWebhook: [];
  rotate: [kind: "webhook" | "webhook_token"];
  copy: [val: string, label: string];
}>();

const { t } = useI18n();
</script>

<template>
  <div class="space-y-4 p-5 text-xs">
    <AppInput
      id="mp-wh-url"
      :modelValue="webhookUrl"
      @update:modelValue="emit('update:webhookUrl', String($event))"
      :label="t('managedPayment.webhookUrlLabel')"
      placeholder="https://api.kamu.com/webhooks/tertaut"
      mono
    />
    <div class="flex flex-wrap gap-2">
      <AppButton variant="accent" :loading="savingSettings" @click="emit('save')">
        {{ t("managedPayment.saveUrl") }}
      </AppButton>
      <AppButton variant="secondary" :loading="testingWebhook" @click="emit('testWebhook')">
        {{ t("managedPayment.sendTestWebhook") }}
      </AppButton>
    </div>

    <div class="grid grid-cols-1 gap-3 border-t-2 border-slate-200 pt-3 sm:grid-cols-2">
      <div class="space-y-1">
        <span class="block font-mono text-[11px] font-bold uppercase text-slate-900">
          {{ t("managedPayment.webhookSecretLabel") }}
        </span>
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
          <span class="min-w-0 flex-1 truncate">
            {{ revealedWebhookSecret || account?.webhookSecretPreview || "whsec_••••" }}
          </span>
          <AppButton
            v-if="revealedWebhookSecret"
            size="sm"
            variant="secondary"
            @click="emit('copy', revealedWebhookSecret, 'Webhook Secret')"
          >
            {{ t("managedPayment.copy") }}
          </AppButton>
          <AppButton size="sm" variant="secondary" @click="emit('rotate', 'webhook')">
            {{ t("managedPayment.rotate") }}
          </AppButton>
        </div>
      </div>

      <div class="space-y-1">
        <span class="block font-mono text-[11px] font-bold uppercase text-slate-900">
          {{ t("managedPayment.webhookTokenLabel") }}
        </span>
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
          <span class="min-w-0 flex-1 truncate">
            {{ revealedWebhookToken || account?.webhookTokenPreview || "whtok_••••" }}
          </span>
          <AppButton
            v-if="revealedWebhookToken"
            size="sm"
            variant="secondary"
            @click="emit('copy', revealedWebhookToken, 'Webhook Token')"
          >
            {{ t("managedPayment.copy") }}
          </AppButton>
          <AppButton size="sm" variant="secondary" @click="emit('rotate', 'webhook_token')">
            {{ t("managedPayment.rotate") }}
          </AppButton>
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
</template>
