<script setup lang="ts">
import { ref } from "vue";
import AppIcon from "./AppIcon.vue";

const mobileOpen = ref(false);
</script>

<template>
  <header class="sticky top-0 z-30 border-b border-slate-200/80 bg-[#FAF8F5]/95 backdrop-blur">
    <div class="mx-auto flex max-w-6xl items-center justify-between px-4 py-3 sm:px-6">
      <a href="/" class="flex items-center gap-2.5 font-semibold tracking-tight text-slate-900">
        <span
          class="flex h-7 w-7 items-center justify-center rounded-md bg-slate-900 text-xs font-bold text-amber-400"
        >
          T
        </span>
        <span>Tertaut</span>
        <span
          class="rounded border border-amber-300/70 bg-amber-50 px-1.5 py-0.5 font-mono text-[10px] font-medium text-amber-800"
        >
          v3.0
        </span>
      </a>

      <nav class="hidden items-center gap-6 text-sm font-medium text-slate-600 md:flex">
        <a href="/pricing/" class="transition hover:text-slate-900">Harga</a>
        <a href="/tools/" class="transition hover:text-slate-900">Dev Tools</a>
        <a href="/portal/" class="transition hover:text-slate-900">Customer Portal</a>
      </nav>

      <div class="hidden items-center gap-3 md:flex">
        <a href="/login/" class="px-2 py-2 text-sm font-medium text-slate-700 hover:text-slate-900">
          Masuk
        </a>
        <a
          href="/dashboard/"
          class="inline-flex min-h-[40px] items-center gap-1.5 rounded-lg bg-slate-900 px-3.5 py-2 text-sm font-semibold text-white transition hover:bg-slate-800"
        >
          <span>Dashboard</span>
          <AppIcon name="arrow-right" :size="14" />
        </a>
      </div>

      <button
        type="button"
        @click="mobileOpen = !mobileOpen"
        :aria-expanded="mobileOpen"
        aria-label="Toggle menu navigasi"
        class="inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-lg border border-slate-200 bg-white text-slate-800 md:hidden"
      >
        <AppIcon :name="mobileOpen ? 'close' : 'menu'" :size="20" />
      </button>
    </div>

    <nav
      v-if="mobileOpen"
      aria-label="Navigasi Mobile"
      class="divide-y divide-slate-200 border-t border-slate-200 bg-white md:hidden"
    >
      <a
        href="/pricing/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-slate-800"
        >Harga</a
      >
      <a
        href="/tools/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-slate-800"
        >Dev Tools</a
      >
      <a
        href="/portal/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-slate-800"
        >Customer Portal</a
      >
      <a
        href="/login/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-slate-800"
        >Masuk</a
      >
      <a
        href="/dashboard/"
        class="flex min-h-[44px] items-center bg-slate-900 px-4 text-sm font-semibold text-white"
      >
        Buka Dashboard
      </a>
    </nav>
  </header>
</template>
