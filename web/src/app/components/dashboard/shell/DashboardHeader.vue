<script setup lang="ts">
import AppIcon from "../../AppIcon.vue";
import AppButton from "../../common/AppButton.vue";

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
        class="hidden min-h-[36px] min-w-[36px] items-center justify-center rounded-none border-[1.5px] border-slate-950 text-slate-900 hover:bg-slate-100 lg:inline-flex"
      >
        <AppIcon name="arrow-left" :size="15" />
      </button>
      <h1 class="truncate text-base font-extrabold tracking-tight text-slate-950">
        {{ title }}
      </h1>
    </div>

    <div class="flex shrink-0 items-center gap-2">
      <AppButton
        v-if="showIssueLicenseAction"
        variant="accent"
        size="sm"
        @click="emit('issueLicense')"
      >
        <AppIcon name="plus" :size="14" />
        <span>Terbitkan</span>
      </AppButton>
      <AppButton v-if="showNewProductAction" variant="accent" size="sm" @click="emit('newProduct')">
        <AppIcon name="plus" :size="14" />
        <span>Baru</span>
      </AppButton>
      <AppButton
        variant="secondary"
        size="sm"
        aria-label="Loncat cepat (⌘K)"
        @click="emit('openCmd')"
      >
        <AppIcon name="search" :size="14" />
        <span class="hidden font-mono sm:inline">⌘K</span>
      </AppButton>
    </div>
  </header>
</template>
