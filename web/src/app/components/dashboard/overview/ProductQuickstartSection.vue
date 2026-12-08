<script setup lang="ts">
import { computed, ref } from "vue";
import {
  QUICKSTART_TABS,
  buildQuickstartSnippet,
  type QuickstartLang,
} from "../../../lib/quickstartSnippets";
import AppButton from "../../common/AppButton.vue";
import AppIcon from "../../AppIcon.vue";

const props = defineProps<{
  origin: string;
  appId: string;
  pubKey: string;
  apiKey: string;
}>();

const emit = defineEmits<{
  copy: [code: string, label: string];
}>();

const activeLang = ref<QuickstartLang>("ts");
const activeTabMeta = computed(
  () => QUICKSTART_TABS.find((t) => t.id === activeLang.value) || QUICKSTART_TABS[0]
);
const code = computed(() =>
  buildQuickstartSnippet(activeLang.value, {
    origin: props.origin,
    appId: props.appId,
    pubKey: props.pubKey,
    apiKey: props.apiKey,
  })
);
</script>

<template>
  <div class="space-y-3 border-2 border-slate-950 bg-surface p-4 wa-cta-offset lg:p-6">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <h2
        class="flex items-center gap-2 text-xs font-extrabold uppercase tracking-wider text-slate-950"
      >
        <AppIcon name="terminal" :size="14" />
        <span>Quickstart &amp; Integrasi SDK</span>
      </h2>
      <AppButton
        variant="ghost"
        size="sm"
        @click="emit('copy', code, `Snippet ${activeTabMeta.label}`)"
      >
        <AppIcon name="copy" :size="13" />
        <span>Salin</span>
      </AppButton>
    </div>
    <div
      class="flex snap-x snap-mandatory items-center gap-4 overflow-x-auto border-b-2 border-slate-950"
    >
      <button
        v-for="tab in QUICKSTART_TABS"
        :key="tab.id"
        type="button"
        @click="activeLang = tab.id"
        :class="
          activeLang === tab.id
            ? 'font-extrabold text-slate-950 underline decoration-amber-500 decoration-2 underline-offset-4'
            : 'font-medium text-slate-600 hover:text-slate-950'
        "
        class="inline-flex min-h-[36px] shrink-0 snap-start items-center text-xs transition-colors"
      >
        {{ tab.label }}
      </button>
    </div>
    <div class="overflow-hidden rounded-none border border-2 border-slate-950 bg-slate-950">
      <div
        class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-800 px-4 py-2 font-mono text-[11px] text-slate-300"
      >
        <span>{{ activeTabMeta.filename }}</span>
        <span class="text-amber-400">{{ activeTabMeta.install }}</span>
      </div>
      <pre
        class="overflow-x-auto p-4 font-mono text-xs leading-relaxed text-slate-100"
      ><code>{{ code }}</code></pre>
    </div>
  </div>
</template>
