<script setup lang="ts">
import BrandLogo from "./BrandLogo.vue";
</script>

<template>
  <footer class="border-t-2 border-slate-950 bg-surface">
    <div
      class="mx-auto flex max-w-6xl flex-col justify-between gap-6 px-4 pt-10 pb-[calc(2.5rem+env(safe-area-inset-bottom))] text-sm text-slate-600 sm:flex-row sm:items-center sm:px-6"
    >
      <div>
        <a href="/" class="inline-flex items-center transition-opacity hover:opacity-85">
          <BrandLogo :size="26" />
        </a>
        <p class="mt-2 text-xs text-slate-600">
          Otomatisasi Lisensi Software, Hak Akses &amp; Pembayaran.
        </p>
        <p class="mt-2 font-mono text-[11px] text-slate-600">
          © {{ new Date().getFullYear() }} Tertaut. Seluruh hak cipta dilindungi.
        </p>
      </div>
      <div
        class="grid grid-cols-2 gap-1 text-xs font-semibold text-slate-700 sm:flex sm:flex-wrap sm:gap-5"
      >
        <a href="/about/" class="inline-flex min-h-[44px] items-center hover:text-slate-950">
          Tentang
        </a>
        <a href="/pricing/" class="inline-flex min-h-[44px] items-center hover:text-slate-950">
          Harga
        </a>
        <a href="/docs/" class="inline-flex min-h-[44px] items-center hover:text-slate-950">
          Dokumentasi
        </a>
        <a href="/portal/" class="inline-flex min-h-[44px] items-center hover:text-slate-950">
          Portal Pelanggan
        </a>
        <a href="/privacy/" class="inline-flex min-h-[44px] items-center hover:text-slate-950">
          Privasi
        </a>
        <a href="/terms/" class="inline-flex min-h-[44px] items-center hover:text-slate-950">
          Syarat &amp; Ketentuan
        </a>
        <a href="/contact/" class="inline-flex min-h-[44px] items-center hover:text-slate-950">
          Kontak
        </a>
      </div>
    </div>
  </footer>
</template>
