<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import AppIcon from "../../AppIcon.vue";

const { locale, setLocale, t } = useI18n();

defineProps<{
  title: string;
  context: "global" | "product";
  showNewProductAction: boolean;
  showIssueLicenseAction?: boolean;
  showAddCustomerAction?: boolean;
  showSimulateAction?: boolean;
  simulating?: boolean;
  productEnvMode?: "live" | "test";
}>();

const emit = defineEmits<{
  toggleMobileSidebar: [];
  openCmd: [];
  newProduct: [];
  issueLicense: [];
  addCustomer: [];
  simulate: [];
  backProducts: [];
}>();
</script>

<template>
  <header
    :class="context === 'product' && productEnvMode === 'test' ? 'bg-amber-50' : 'bg-surface'"
    class="sticky top-0 z-30 flex h-14 shrink-0 items-center justify-between gap-3 border-b-2 border-slate-950 px-4 transition-colors lg:px-6"
  >
    <div class="flex min-w-0 items-center gap-3">
      <button
        type="button"
        @click="emit('toggleMobileSidebar')"
        :aria-label="t('header.toggleNav')"
        class="-ml-2 inline-flex min-h-[44px] min-w-[44px] items-center justify-center rounded-none text-slate-900 hover:bg-slate-100 lg:hidden"
      >
        <AppIcon name="menu" :size="20" />
      </button>
      <button
        v-if="context === 'product'"
        type="button"
        @click="emit('backProducts')"
        :aria-label="t('header.backProducts')"
        class="hidden min-h-[36px] min-w-[36px] items-center justify-center rounded-none text-slate-700 hover:bg-slate-100 hover:text-slate-950 lg:inline-flex"
      >
        <AppIcon name="arrow-left" :size="15" />
      </button>
      <h1 class="truncate text-base font-extrabold tracking-tight text-slate-950">
        {{ title }}
      </h1>
      <span
        v-if="context === 'product'"
        :class="
          productEnvMode === 'test'
            ? 'bg-amber-400 text-slate-950'
            : 'bg-emerald-300 text-slate-950'
        "
        class="hidden shrink-0 items-center gap-1.5 border-2 border-slate-950 px-2 py-0.5 font-mono text-[10px] font-extrabold uppercase sm:inline-flex"
      >
        <span
          :class="productEnvMode === 'test' ? 'bg-slate-950' : 'bg-emerald-700'"
          class="h-1.5 w-1.5"
        ></span>
        <span>{{ productEnvMode === "test" ? "TEST MODE" : "LIVE" }}</span>
      </span>
    </div>

    <div class="flex shrink-0 items-center gap-1.5 sm:gap-2">
      <div
        role="group"
        :aria-label="t('header.langAria')"
        class="hidden border-2 border-slate-950 bg-surface sm:inline-flex"
      >
        <button
          type="button"
          @click="setLocale('id')"
          :aria-pressed="locale === 'id'"
          :class="
            locale === 'id'
              ? 'bg-amber-400 text-slate-950'
              : 'bg-surface text-slate-600 hover:bg-slate-100 hover:text-slate-950'
          "
          class="min-h-[34px] px-2 font-mono text-[11px] font-extrabold transition-colors"
        >
          ID
        </button>
        <button
          type="button"
          @click="setLocale('en')"
          :aria-pressed="locale === 'en'"
          :class="
            locale === 'en'
              ? 'bg-amber-400 text-slate-950'
              : 'bg-surface text-slate-600 hover:bg-slate-100 hover:text-slate-950'
          "
          class="min-h-[34px] border-l-2 border-slate-950 px-2 font-mono text-[11px] font-extrabold transition-colors"
        >
          EN
        </button>
      </div>

      <button
        v-if="showSimulateAction"
        type="button"
        :disabled="simulating"
        @click="emit('simulate')"
        class="inline-flex min-h-[32px] items-center gap-1 rounded-none border-2 border-slate-950 bg-amber-400 px-2 text-[11px] font-extrabold text-slate-950 transition hover:bg-amber-300 disabled:opacity-50 sm:min-h-[34px] sm:gap-1.5 sm:px-3 sm:text-xs sm:wa-btn-neo"
      >
        <AppIcon name="zap" :size="13" />
        <span>{{ simulating ? "..." : "Simulasi" }}</span>
      </button>
      <button
        v-if="showIssueLicenseAction"
        type="button"
        @click="emit('issueLicense')"
        class="inline-flex min-h-[32px] items-center gap-1 rounded-none border-2 border-slate-950 bg-amber-400 px-2 text-[11px] font-extrabold text-slate-950 transition hover:bg-amber-300 sm:min-h-[34px] sm:gap-1.5 sm:px-3 sm:text-xs sm:wa-btn-neo"
      >
        <AppIcon name="key" :size="13" />
        <span>{{ t("header.issueLicense") }}</span>
      </button>
      <button
        v-if="showAddCustomerAction"
        type="button"
        @click="emit('addCustomer')"
        class="inline-flex min-h-[32px] items-center gap-1 rounded-none border-2 border-slate-950 bg-amber-400 px-2 text-[11px] font-extrabold text-slate-950 transition hover:bg-amber-300 sm:min-h-[34px] sm:gap-1.5 sm:px-3 sm:text-xs sm:wa-btn-neo"
      >
        <AppIcon name="plus" :size="13" />
        <span>{{ t("header.addCustomer") }}</span>
      </button>
      <button
        v-if="showNewProductAction"
        type="button"
        @click="emit('newProduct')"
        class="inline-flex min-h-[32px] items-center gap-1 rounded-none border-2 border-slate-950 bg-amber-400 px-2 text-[11px] font-extrabold text-slate-950 transition hover:bg-amber-300 sm:min-h-[34px] sm:gap-1.5 sm:px-3 sm:text-xs sm:wa-btn-neo"
      >
        <AppIcon name="plus" :size="13" />
        <span>{{ t("header.newProduct") }}</span>
      </button>
      <button
        type="button"
        :aria-label="t('header.quickJump')"
        @click="emit('openCmd')"
        class="hidden min-h-[34px] items-center gap-1.5 rounded-none border-2 border-slate-950 bg-surface px-2.5 text-xs font-bold text-slate-950 wa-btn-neo transition hover:bg-slate-50 sm:inline-flex"
      >
        <AppIcon name="terminal" :size="14" />
        <span class="font-mono">⌘K</span>
      </button>
    </div>
  </header>
</template>
