<script setup lang="ts">
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";
import { useI18n } from "../../../composables/useI18n";

const { t } = useI18n();

defineProps<{
  appId: string;
  aiPrompt: string;
  verifying: boolean;
  verifyResult: {
    ready: boolean;
    pricesCount: number;
    entitlementsCount: number;
    mappingsCount: number;
    hasPublicKey: boolean;
  } | null;
}>();

const emit = defineEmits<{
  copyPrompt: [];
  verify: [];
}>();
</script>

<template>
  <div class="divide-y-2 divide-slate-950 border-2 border-slate-950 bg-surface wa-cta-offset">
    <div
      class="flex min-h-[44px] flex-wrap items-center justify-between gap-2 bg-slate-50 px-4 py-2 lg:px-6"
    >
      <div class="flex flex-wrap items-center gap-2.5">
        <h2
          class="flex items-center gap-2 text-xs font-extrabold uppercase tracking-wider text-slate-950"
        >
          <AppIcon name="zap" :size="14" />
          <span>{{ t("overviewSub.verifyStrip.title") }}</span>
        </h2>
        <AppBadge variant="signal" tone="success">{{
          t("overviewSub.verifyStrip.readyBadge")
        }}</AppBadge>
      </div>

      <div class="flex items-center gap-2">
        <AppButton variant="secondary" size="sm" :loading="verifying" @click="emit('verify')">
          <AppIcon name="shield" :size="13" />
          <span>{{
            verifying
              ? t("overviewSub.verifyStrip.verifying")
              : t("overviewSub.verifyStrip.verifyBtn")
          }}</span>
        </AppButton>
        <AppButton variant="accent" size="sm" @click="emit('copyPrompt')">
          <AppIcon name="copy" :size="13" />
          <span>{{ t("overviewSub.verifyStrip.copyPrompt") }}</span>
        </AppButton>
      </div>
    </div>

    <div class="bg-surface px-4 py-3.5 lg:px-6">
      <pre
        class="overflow-x-auto whitespace-pre-wrap break-words font-mono text-[11px] leading-relaxed text-slate-900"
        >{{ aiPrompt }}</pre>
    </div>

    <div
      v-if="verifyResult"
      :class="verifyResult.ready ? 'bg-emerald-50 text-emerald-950' : 'bg-amber-50 text-amber-950'"
      class="flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-2 font-mono text-[11px] font-bold lg:px-6"
    >
      <span>{{
        verifyResult.ready
          ? t("overviewSub.verifyStrip.verifiedReady")
          : t("overviewSub.verifyStrip.incomplete")
      }}</span>
      <span>{{
        verifyResult.hasPublicKey
          ? t("overviewSub.verifyStrip.pubKeyOk")
          : t("overviewSub.verifyStrip.pubKeyEmpty")
      }}</span>
      <span>{{ t("overviewSub.verifyStrip.pricesCount", { n: verifyResult.pricesCount }) }}</span>
      <span>{{
        t("overviewSub.verifyStrip.entitlementsCount", { n: verifyResult.entitlementsCount })
      }}</span>
      <span>{{
        t("overviewSub.verifyStrip.mappingsCount", { n: verifyResult.mappingsCount })
      }}</span>
    </div>
  </div>
</template>
