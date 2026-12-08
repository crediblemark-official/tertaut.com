<script setup lang="ts">
import AppIcon from "../../AppIcon.vue";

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
  <div class="space-y-3 border-2 border-slate-950 bg-surface px-4 py-3 text-xs">
    <div class="grid grid-cols-1 items-center gap-2 sm:grid-cols-3">
      <div class="font-mono font-bold text-emerald-700">✓ 1. Produk &amp; Harga Siap</div>
      <div>
        <button
          type="button"
          @click="emit('copyPrompt')"
          class="font-mono font-bold underline decoration-amber-500"
        >
          2. Salin Prompt AI &amp; Pasang
        </button>
      </div>
      <div class="sm:text-right">
        <button
          type="button"
          :disabled="verifying"
          @click="emit('verify')"
          class="inline-flex items-center gap-1.5 border-2 border-slate-950 bg-amber-300 px-2.5 py-1 font-mono text-[11px] font-extrabold text-slate-950 transition hover:bg-amber-200 disabled:opacity-50"
        >
          <AppIcon name="shield" :size="12" />
          <span>{{ verifying ? "Memeriksa..." : "Verifikasi Setup" }}</span>
        </button>
      </div>
    </div>
    <div class="border-t border-slate-200 pt-2">
      <pre
        class="overflow-x-auto whitespace-pre-wrap border border-slate-950 bg-slate-50 p-3 font-mono text-[11px] leading-relaxed text-slate-900"
        >{{ aiPrompt }}</pre>
    </div>
    <div
      v-if="verifyResult"
      :class="
        verifyResult.ready
          ? 'border-emerald-700 bg-emerald-50 text-emerald-950'
          : 'border-amber-600 bg-amber-50 text-amber-950'
      "
      class="flex flex-wrap items-center gap-x-4 gap-y-1 border-t border-slate-200 pt-2 font-mono text-[11px] font-bold"
    >
      <span>{{ verifyResult.ready ? "✓ Terverifikasi & Siap" : "! Belum Lengkap" }}</span>
      <span>{{ verifyResult.hasPublicKey ? "✓ Public Key Aktif" : "✗ Public Key Kosong" }}</span>
      <span>• {{ verifyResult.pricesCount }} Paket Harga</span>
      <span>• {{ verifyResult.entitlementsCount }} Entitlement</span>
      <span>• {{ verifyResult.mappingsCount }} Mapping</span>
    </div>
  </div>
</template>
