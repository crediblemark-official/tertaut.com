<script setup lang="ts">
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";
import AppButton from "../../common/AppButton.vue";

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
          <span>Prompt Integrasi AI</span>
        </h2>
        <AppBadge variant="signal" tone="success">Produk &amp; Harga Siap</AppBadge>
      </div>

      <div class="flex items-center gap-2">
        <AppButton variant="secondary" size="sm" :loading="verifying" @click="emit('verify')">
          <AppIcon name="shield" :size="13" />
          <span>{{ verifying ? "Memeriksa..." : "Verifikasi Setup" }}</span>
        </AppButton>
        <AppButton variant="accent" size="sm" @click="emit('copyPrompt')">
          <AppIcon name="copy" :size="13" />
          <span>Salin Prompt</span>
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
      <span>{{ verifyResult.ready ? "✓ Terverifikasi & Siap" : "! Belum Lengkap" }}</span>
      <span>{{ verifyResult.hasPublicKey ? "✓ Public Key Aktif" : "✗ Public Key Kosong" }}</span>
      <span>• {{ verifyResult.pricesCount }} Paket Harga</span>
      <span>• {{ verifyResult.entitlementsCount }} Entitlement</span>
      <span>• {{ verifyResult.mappingsCount }} Mapping</span>
    </div>
  </div>
</template>
