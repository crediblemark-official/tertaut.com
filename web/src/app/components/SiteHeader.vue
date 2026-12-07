<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";
import AppIcon from "./AppIcon.vue";

const mobileOpen = ref(false);

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") mobileOpen.value = false;
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <header class="sticky top-0 z-30 border-b border-zinc-900/15 bg-[#FAF8F5]/95 backdrop-blur">
    <div class="mx-auto flex max-w-6xl items-center justify-between px-4 py-3 sm:px-6">
      <a href="/" class="flex items-center gap-2.5 font-bold tracking-tight text-zinc-950">
        <span
          class="flex h-7 w-7 items-center justify-center border-2 border-zinc-950 bg-amber-300 text-xs font-bold text-zinc-950 shadow-[2px_2px_0_#09090b]"
        >
          T
        </span>
        <span>Tertaut</span>
        <span class="brutal-badge-beta">v3</span>
      </a>

      <nav class="hidden items-center gap-6 text-sm font-medium text-zinc-700 md:flex">
        <a href="/pricing/" class="transition hover:text-zinc-950">Harga</a>
        <a href="/docs/" class="transition hover:text-zinc-950">Docs</a>
        <a href="/tools/" class="transition hover:text-zinc-950">Dev Tools</a>
        <a href="/portal/" class="transition hover:text-zinc-950">Customer Portal</a>
      </nav>

      <div class="hidden items-center gap-3 md:flex">
        <a href="/login/" class="px-2 py-2 text-sm font-semibold text-zinc-700 hover:text-zinc-950">
          Masuk
        </a>
        <a href="/dashboard/products" class="brutal-btn text-sm">
          <span>Dashboard</span>
          <AppIcon name="arrow-right" :size="14" />
        </a>
      </div>

      <button
        type="button"
        @click="mobileOpen = !mobileOpen"
        :aria-expanded="mobileOpen"
        aria-label="Toggle menu navigasi"
        class="inline-flex min-h-[44px] min-w-[44px] items-center justify-center border-2 border-zinc-950 bg-white text-zinc-950 shadow-[2px_2px_0_#09090b] md:hidden"
      >
        <AppIcon :name="mobileOpen ? 'close' : 'menu'" :size="20" />
      </button>
    </div>

    <nav
      v-if="mobileOpen"
      aria-label="Navigasi Mobile"
      class="divide-y divide-zinc-900/15 border-t border-zinc-900/15 bg-white md:hidden"
    >
      <a
        href="/pricing/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-zinc-800"
        >Harga</a
      >
      <a href="/docs/" class="flex min-h-[44px] items-center px-4 text-sm font-medium text-zinc-800"
        >Docs</a
      >
      <a
        href="/tools/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-zinc-800"
        >Dev Tools</a
      >
      <a
        href="/portal/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-zinc-800"
        >Customer Portal</a
      >
      <a
        href="/login/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-zinc-800"
        >Masuk</a
      >
      <a
        href="/dashboard/products"
        class="flex min-h-[44px] items-center bg-zinc-950 px-4 text-sm font-semibold text-white"
      >
        Buka Dashboard
      </a>
    </nav>
  </header>
</template>
