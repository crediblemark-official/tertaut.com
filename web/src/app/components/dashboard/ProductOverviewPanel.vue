<script setup lang="ts">
import AppIcon from "../AppIcon.vue";

defineProps<{
  appId: string;
  appType: string;
  activeLicensesCount: number;
  connectorsCount: number;
  publicKey: string;
}>();

const emit = defineEmits<{
  copyKey: [];
  goLicenses: [];
}>();
</script>

<template>
  <section class="space-y-8">
    <div
      class="grid grid-cols-1 divide-y divide-zinc-200 border-y border-zinc-200 sm:grid-cols-2 sm:divide-x sm:divide-y-0 lg:grid-cols-4"
    >
      <div class="py-4 sm:pr-5">
        <div class="text-[11px] font-medium uppercase tracking-wider text-zinc-400">
          Lisensi Aktif
        </div>
        <div class="mt-1 text-2xl font-semibold tabular-nums text-zinc-950">
          {{ activeLicensesCount }}
        </div>
        <div class="mt-0.5 text-xs text-emerald-700">Siap verifikasi Ed25519</div>
      </div>
      <div class="py-4 sm:px-5">
        <div class="text-[11px] font-medium uppercase tracking-wider text-zinc-400">
          Tipe Produk
        </div>
        <div class="mt-1 font-mono text-sm font-semibold text-zinc-950">{{ appType }}</div>
        <div class="mt-0.5 text-xs text-zinc-500">Node-locked &amp; Floating</div>
      </div>
      <div class="py-4 sm:px-5">
        <div class="text-[11px] font-medium uppercase tracking-wider text-zinc-400">
          Konektor Aktif
        </div>
        <div class="mt-1 text-2xl font-semibold tabular-nums text-zinc-950">
          {{ connectorsCount }}
        </div>
        <div class="mt-0.5 text-xs text-zinc-500">Dual-Track MoR</div>
      </div>
      <div class="flex flex-col justify-between py-4 sm:pl-5">
        <div class="text-[11px] font-medium uppercase tracking-wider text-zinc-400">Aksi Cepat</div>
        <button
          @click="emit('goLicenses')"
          class="mt-2 inline-flex w-full items-center justify-center gap-1.5 rounded border border-zinc-200 px-3 py-1.5 text-xs font-medium text-zinc-900 transition-colors hover:border-zinc-400"
        >
          <AppIcon name="zap" :size="14" />
          <span>Kelola Lisensi</span>
        </button>
      </div>
    </div>

    <div class="space-y-2">
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-sm font-semibold text-zinc-950">
            Ed25519 Public Key &amp; SDK Quickstart
          </h2>
          <p class="text-xs text-zinc-500">
            Verifikasi offline &lt;1 ms tanpa server menggunakan @tertaut/sdk atau tertaut-sdk
            (Rust).
          </p>
        </div>
        <button
          @click="emit('copyKey')"
          class="text-xs font-medium text-zinc-600 hover:text-zinc-950"
        >
          Salin Public Key
        </button>
      </div>
      <div class="overflow-hidden rounded border border-zinc-800 bg-zinc-950">
        <div class="border-b border-zinc-800 px-3 py-1.5 font-mono text-[10px] text-zinc-400">
          typescript · @tertaut/sdk
        </div>
        <pre
          class="overflow-x-auto p-4 font-mono text-xs text-zinc-100"
        ><code>import { verifyEd25519LeaseOffline } from "@tertaut/sdk";

const res = await verifyEd25519LeaseOffline(lease, {
  publicKeyB64: "{{ publicKey || 'ed25519_public_key' }}",
  currentHwid: deviceHwid,
});</code></pre>
      </div>
    </div>
  </section>
</template>
