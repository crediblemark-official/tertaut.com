<script setup lang="ts">
import AppIcon from "../../AppIcon.vue";

defineProps<{
  title: string;
  context: "global" | "product";
  showNewProductAction: boolean;
  showIssueLicenseAction?: boolean;
}>();

const emit = defineEmits<{
  toggleMobileSidebar: [];
  openCmd: [];
  newProduct: [];
  issueLicense: [];
  backProducts: [];
}>();
</script>

<template>
  <header
    class="sticky top-0 z-30 flex h-14 shrink-0 items-center justify-between gap-3 border-b-2 border-slate-950 bg-surface px-4 lg:px-6"
  >
    <div class="flex min-w-0 items-center gap-3">
      <button
        type="button"
        @click="emit('toggleMobileSidebar')"
        aria-label="Toggle menu navigasi"
        class="-ml-2 inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-none text-slate-900 hover:bg-slate-100 lg:hidden"
      >
        <AppIcon name="menu" :size="20" />
      </button>
      <button
        v-if="context === 'product'"
        type="button"
        @click="emit('backProducts')"
        aria-label="Kembali ke semua produk"
        class="hidden min-h-[36px] min-w-[36px] items-center justify-center rounded-none text-slate-700 hover:bg-slate-100 hover:text-slate-950 lg:inline-flex"
      >
        <AppIcon name="arrow-left" :size="15" />
      </button>
      <h1 class="truncate text-base font-extrabold tracking-tight text-slate-950">
        {{ title }}
      </h1>
    </div>

    <div class="flex shrink-0 items-center gap-3">
      <button
        v-if="showIssueLicenseAction"
        type="button"
        @click="emit('issueLicense')"
        class="inline-flex min-h-[36px] items-center gap-1.5 text-xs font-bold text-slate-950 underline decoration-amber-500 decoration-2 underline-offset-4 transition hover:text-amber-700"
      >
        <AppIcon name="key" :size="14" />
        <span>Terbitkan</span>
      </button>
      <button
        v-if="showNewProductAction"
        type="button"
        @click="emit('newProduct')"
        class="inline-flex min-h-[36px] items-center gap-1.5 text-xs font-bold text-slate-950 underline decoration-amber-500 decoration-2 underline-offset-4 transition hover:text-amber-700"
      >
        <AppIcon name="plus" :size="14" />
        <span>Baru</span>
      </button>
      <button
        type="button"
        aria-label="Loncat cepat (⌘K)"
        @click="emit('openCmd')"
        class="inline-flex min-h-[36px] items-center gap-1.5 text-xs font-semibold text-slate-700 transition hover:text-slate-950"
      >
        <AppIcon name="terminal" :size="14" />
        <span class="hidden font-mono sm:inline">⌘K</span>
      </button>
    </div>
  </header>
</template>
