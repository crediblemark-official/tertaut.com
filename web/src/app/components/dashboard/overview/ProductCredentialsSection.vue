<script setup lang="ts">
import { computed } from "vue";
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import { useI18n } from "../../../composables/useI18n";

const { t } = useI18n();

const props = defineProps<{
  appId: string;
  publicKey: string;
  viewMode: "live" | "test";
  displayApiKey: string;
  activeRevealedKey: string;
  confirmRotateApiKey: boolean;
  confirmRotateTestApiKey: boolean;
  rotatingApiKey: boolean;
  rotatingTestApiKey: boolean;
}>();

const emit = defineEmits<{
  copyEnv: [];
  copyPrompt: [];
  copyAppId: [];
  copyPubKey: [];
  copyApiKey: [];
  rotateLive: [];
  cancelRotateLive: [];
  rotateTest: [];
  cancelRotateTest: [];
}>();

const isConfirmingRotate = computed(() =>
  props.viewMode === "test" ? props.confirmRotateTestApiKey : props.confirmRotateApiKey
);
const isRotating = computed(() =>
  props.viewMode === "test" ? props.rotatingTestApiKey : props.rotatingApiKey
);

function onRotate() {
  if (props.viewMode === "test") emit("rotateTest");
  else emit("rotateLive");
}

function onCancelRotate() {
  if (props.viewMode === "test") emit("cancelRotateTest");
  else emit("cancelRotateLive");
}
</script>

<template>
  <div class="divide-y-2 divide-slate-950 border-2 border-slate-950 bg-surface wa-cta-offset">
    <div
      class="flex min-h-[44px] flex-wrap items-center justify-between gap-2 bg-slate-50 px-4 py-1.5 lg:px-6"
    >
      <h2
        class="flex items-center gap-2 text-xs font-extrabold uppercase tracking-wider text-slate-950"
      >
        <AppIcon name="key" :size="14" />
        <span>{{ t("overviewSub.credentials.title") }}</span>
      </h2>
      <div class="flex items-center gap-2">
        <AppButton variant="accent" size="sm" @click="emit('copyPrompt')">
          <AppIcon name="zap" :size="13" />
          <span>{{ t("overviewSub.credentials.copyPrompt") }}</span>
        </AppButton>
        <AppButton variant="ghost" size="sm" @click="emit('copyEnv')">
          <AppIcon name="copy" :size="13" />
          <span>{{ t("overviewSub.credentials.copyEnv") }}</span>
        </AppButton>
      </div>
    </div>

    <div
      class="flex min-h-[48px] flex-col gap-2 px-4 py-2 sm:flex-row sm:items-center sm:justify-between lg:px-6"
    >
      <div class="flex min-w-0 flex-wrap items-center gap-2">
        <span class="text-xs font-bold text-slate-950">App ID</span>
        <AppBadge>{{ t("overviewSub.credentials.appIdBadge") }}</AppBadge>
      </div>
      <div class="flex shrink-0 items-center gap-2">
        <code
          class="border-2 border-slate-950 bg-slate-100 px-2.5 py-1 font-mono text-xs font-bold text-slate-950"
        >
          {{ appId }}
        </code>
        <AppButton variant="ghost" size="sm" @click="emit('copyAppId')">
          <AppIcon name="copy" :size="13" />
          <span>{{ t("overviewSub.credentials.copy") }}</span>
        </AppButton>
      </div>
    </div>

    <div
      class="flex min-h-[48px] flex-col gap-2 px-4 py-2 sm:flex-row sm:items-center sm:justify-between lg:px-6"
    >
      <div class="flex min-w-0 flex-wrap items-center gap-2">
        <span class="text-xs font-bold text-slate-950">Ed25519 Public Key</span>
        <AppBadge tone="success">TERTAUT_PUBLIC_KEY · OFFLINE</AppBadge>
      </div>
      <div class="flex min-w-0 items-center gap-2 sm:max-w-md">
        <code
          class="min-w-0 truncate border-2 border-slate-950 bg-slate-100 px-2.5 py-1 font-mono text-xs text-slate-950"
          :title="publicKey"
        >
          {{ publicKey || t("overviewSub.credentials.loadingPubKey") }}
        </code>
        <AppButton variant="ghost" size="sm" class="shrink-0" @click="emit('copyPubKey')">
          <AppIcon name="copy" :size="13" />
          <span>{{ t("overviewSub.credentials.copy") }}</span>
        </AppButton>
      </div>
    </div>

    <div class="space-y-2 px-4 py-2 lg:px-6">
      <div class="flex min-h-[32px] flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
        <div class="flex min-w-0 flex-wrap items-center gap-2">
          <span class="text-xs font-bold text-slate-950">S2S Secret API Key</span>
          <AppBadge :tone="viewMode === 'test' ? 'info' : 'warning'">
            {{ viewMode === "test" ? "TERTAUT_API_KEY · TEST" : "TERTAUT_API_KEY · LIVE" }}
          </AppBadge>
        </div>
        <div class="min-w-0 flex-wrap items-center gap-2 sm:flex">
          <code
            :class="
              activeRevealedKey
                ? 'border-amber-300 bg-amber-50 font-bold'
                : 'border-slate-950 bg-slate-100'
            "
            class="min-w-0 max-w-full break-all border px-2.5 py-1 font-mono text-xs text-slate-900"
          >
            {{ displayApiKey }}
          </code>
          <AppButton
            v-if="activeRevealedKey"
            variant="accent"
            size="sm"
            @click="emit('copyApiKey')"
          >
            <AppIcon name="copy" :size="13" />
            <span>{{ t("overviewSub.credentials.copy") }}</span>
          </AppButton>
          <AppButton
            :variant="isConfirmingRotate ? 'danger' : 'ghost'"
            size="sm"
            :loading="isRotating"
            @click="onRotate"
          >
            <AppIcon v-if="!isConfirmingRotate" name="refresh" :size="13" />
            <span>{{
              isConfirmingRotate
                ? t("overviewSub.credentials.confirm")
                : t("overviewSub.credentials.regenerate")
            }}</span>
          </AppButton>
          <AppButton v-if="isConfirmingRotate" variant="ghost" size="sm" @click="onCancelRotate">
            {{ t("overviewSub.credentials.cancel") }}
          </AppButton>
        </div>
      </div>

      <p
        v-if="isConfirmingRotate"
        class="border border-rose-200 bg-rose-50 px-3 py-2 text-xs font-medium text-rose-800"
      >
        {{ t("overviewSub.credentials.rotateWarn") }}
      </p>
      <p
        v-else-if="activeRevealedKey"
        class="border border-amber-200 bg-amber-50 px-3 py-2 text-xs font-medium text-amber-900"
      >
        {{ t("overviewSub.credentials.revealNote") }}
      </p>
    </div>
  </div>
</template>
