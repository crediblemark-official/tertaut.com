<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import AppIcon from "../../AppIcon.vue";

defineProps<{
  context: "global" | "product";
  collapsed: boolean;
  productEnvMode?: "live" | "test";
  switchingMode?: boolean;
  planLabel: string;
  activations: number;
  maxActivations: number | null;
}>();

const emit = defineEmits<{
  switchGlobal: [id: string];
  switchProductMode: [mode: "live" | "test"];
  signOut: [];
}>();

const { locale, setLocale, t } = useI18n();
</script>

<template>
  <div class="space-y-3 border-t-2 border-slate-950 bg-slate-100 p-3 text-xs text-slate-700">
    <div
      v-if="context === 'product' && !collapsed"
      class="grid grid-cols-2 border-2 border-slate-950 bg-surface p-0.5 font-mono text-[11px] font-extrabold"
    >
      <button
        type="button"
        :disabled="switchingMode"
        @click="emit('switchProductMode', 'live')"
        :class="
          productEnvMode !== 'test'
            ? 'bg-slate-950 text-white'
            : 'text-slate-600 hover:text-slate-950'
        "
        class="inline-flex min-h-[30px] items-center justify-center gap-1.5 uppercase transition-colors disabled:opacity-60"
      >
        <span v-if="productEnvMode !== 'test'" class="h-1.5 w-1.5 bg-emerald-400"></span>
        <span>LIVE</span>
      </button>
      <button
        type="button"
        :disabled="switchingMode"
        @click="emit('switchProductMode', 'test')"
        :class="
          productEnvMode === 'test'
            ? 'bg-amber-400 text-slate-950'
            : 'text-slate-600 hover:text-slate-950'
        "
        class="inline-flex min-h-[30px] items-center justify-center gap-1.5 uppercase transition-colors disabled:opacity-60"
      >
        <span v-if="productEnvMode === 'test'" class="h-1.5 w-1.5 bg-slate-950"></span>
        <span>TEST</span>
      </button>
    </div>

    <div v-if="!collapsed" class="space-y-1.5 border-2 border-slate-950 bg-surface p-2.5">
      <div class="flex items-center justify-between">
        <span class="font-mono text-[10px] font-bold uppercase text-slate-600">{{
          t("status.planLabel")
        }}</span>
        <span class="font-extrabold text-slate-950">{{ planLabel }}</span>
      </div>
      <div class="flex items-center justify-between">
        <span class="font-mono text-[10px] font-bold uppercase text-slate-600">{{
          t("status.activations")
        }}</span>
        <span class="font-mono font-bold tabular-nums text-slate-950">
          {{ activations }} / {{ maxActivations ?? "∞" }}
        </span>
      </div>
      <div class="h-2 w-full overflow-hidden rounded-none border-2 border-slate-950 bg-slate-200">
        <div
          class="h-full bg-amber-400 transition-all"
          :style="{
            width: `${maxActivations ? Math.min(100, Math.round((activations / maxActivations) * 100)) : 0}%`,
          }"
        ></div>
      </div>
    </div>

    <div
      v-if="!collapsed"
      class="flex items-center justify-between border-2 border-slate-950 bg-surface px-2.5 py-1.5 sm:hidden"
    >
      <span class="font-mono text-[10px] font-bold uppercase text-slate-600">{{
        t("header.langAria")
      }}</span>
      <div class="inline-flex border-2 border-slate-950">
        <button
          type="button"
          @click="setLocale('id')"
          :class="locale === 'id' ? 'bg-amber-400 text-slate-950' : 'text-slate-600'"
          class="px-2 py-0.5 font-mono text-[11px] font-extrabold"
        >
          ID
        </button>
        <button
          type="button"
          @click="setLocale('en')"
          :class="locale === 'en' ? 'bg-amber-400 text-slate-950' : 'text-slate-600'"
          class="border-l-2 border-slate-950 px-2 py-0.5 font-mono text-[11px] font-extrabold"
        >
          EN
        </button>
      </div>
    </div>

    <div :class="collapsed ? 'flex flex-col items-center gap-2' : 'flex items-center gap-2'">
      <button
        v-if="context === 'product'"
        type="button"
        @click="emit('switchGlobal', 'products')"
        :title="t('common.allProducts')"
        class="inline-flex min-h-[40px] min-w-[40px] items-center justify-center rounded-none border-2 border-slate-950 bg-surface text-slate-950 wa-btn-neo hover:bg-slate-50"
      >
        <AppIcon name="arrow-left" :size="15" />
      </button>
      <button
        type="button"
        @click="emit('signOut')"
        :class="collapsed ? 'w-11 px-0' : 'flex-1 px-3'"
        class="inline-flex min-h-[40px] items-center justify-center gap-2 rounded-none border-2 border-slate-950 bg-surface text-xs font-extrabold text-slate-950 wa-btn-neo hover:bg-rose-50"
      >
        <AppIcon name="logout" :size="14" />
        <span v-if="!collapsed">{{ t("nav.logout") }}</span>
      </button>
    </div>
  </div>
</template>
