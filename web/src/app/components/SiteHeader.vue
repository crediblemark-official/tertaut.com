<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";
import AppIcon from "./AppIcon.vue";
import BrandLogo from "./BrandLogo.vue";
import AppButton from "./common/AppButton.vue";

const mobileOpen = ref(false);

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") mobileOpen.value = false;
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <header class="sticky top-0 z-30 border-b border-slate-200 bg-canvas/95 backdrop-blur-md">
    <div class="mx-auto flex h-14 max-w-6xl items-center justify-between px-4 sm:px-6">
      <a href="/" class="flex items-center transition-opacity hover:opacity-85">
        <BrandLogo :size="28" badge="v3" />
      </a>

      <nav class="hidden items-center gap-6 text-sm font-medium text-slate-600 md:flex">
        <a href="/pricing/" class="transition-colors hover:text-slate-950">Harga</a>
        <a href="/docs/" class="transition-colors hover:text-slate-950">Docs</a>
        <a href="/tools/" class="transition-colors hover:text-slate-950">Dev Tools</a>
        <a href="/portal/" class="transition-colors hover:text-slate-950">Customer Portal</a>
      </nav>

      <div class="hidden items-center gap-3 md:flex">
        <a
          href="/login/"
          class="inline-flex min-h-[36px] items-center px-3 text-sm font-semibold text-slate-700 transition-colors hover:text-slate-950"
        >
          Masuk
        </a>
        <a href="/dashboard/products">
          <AppButton size="sm">
            <span>Dashboard</span>
            <AppIcon name="arrow-right" :size="14" />
          </AppButton>
        </a>
      </div>

      <button
        type="button"
        @click="mobileOpen = !mobileOpen"
        :aria-expanded="mobileOpen"
        aria-label="Toggle menu navigasi"
        class="inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-lg border border-slate-200 bg-surface text-slate-950 transition hover:bg-slate-50 md:hidden"
      >
        <AppIcon :name="mobileOpen ? 'close' : 'menu'" :size="20" />
      </button>
    </div>

    <nav
      v-if="mobileOpen"
      aria-label="Navigasi Mobile"
      class="divide-y divide-slate-200 border-t border-slate-200 bg-surface md:hidden"
    >
      <a
        href="/pricing/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-slate-800"
      >
        Harga
      </a>
      <a
        href="/docs/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-slate-800"
      >
        Docs
      </a>
      <a
        href="/tools/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-slate-800"
      >
        Dev Tools
      </a>
      <a
        href="/portal/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-slate-800"
      >
        Customer Portal
      </a>
      <a
        href="/login/"
        class="flex min-h-[44px] items-center px-4 text-sm font-medium text-slate-800"
      >
        Masuk
      </a>
      <a
        href="/dashboard/products"
        class="flex min-h-[44px] items-center justify-between bg-slate-950 px-4 text-sm font-semibold text-white"
      >
        <span>Buka Dashboard</span>
        <AppIcon name="arrow-right" :size="15" />
      </a>
    </nav>
  </header>
</template>
