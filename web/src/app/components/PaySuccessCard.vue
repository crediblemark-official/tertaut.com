<script setup lang="ts">
import AppButton from "./common/AppButton.vue";

defineProps<{
  issuedKey: string;
  email: string;
  copied: boolean;
  successUrl?: string;
  businessName?: string;
}>();

const emit = defineEmits<{
  copy: [];
}>();
</script>

<template>
  <div
    class="mt-6 rounded-none border-2 border-slate-950 bg-emerald-50 p-4 text-xs text-emerald-950 wa-cta-offset"
  >
    <div class="font-bold">Pembayaran Sukses &amp; Lisensi Terbit</div>
    <div
      class="mt-2.5 flex items-center justify-between gap-2 rounded-none border-2 border-slate-950 bg-surface px-3 py-2 font-mono text-sm font-bold text-slate-950"
    >
      <span class="truncate">{{ issuedKey }}</span>
      <AppButton variant="secondary" size="sm" @click="emit('copy')">
        {{ copied ? "Disalin" : "Salin" }}
      </AppButton>
    </div>
    <p class="mt-2.5 text-xs text-emerald-900">
      Kunci lisensi dikirim ke <strong>{{ email }}</strong
      >. Kelola perangkat di <a href="/portal/" class="font-semibold underline">Customer Portal</a>.
    </p>
    <a
      v-if="successUrl"
      :href="successUrl"
      class="mt-3 inline-flex items-center font-mono text-xs font-bold text-emerald-950 underline"
    >
      Kembali ke {{ businessName || "Aplikasi" }} →
    </a>
  </div>
</template>
