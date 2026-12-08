<script setup lang="ts">
import { computed, ref } from "vue";
import {
  QUICKSTART_TABS,
  buildQuickstartSnippet,
  type QuickstartLang,
} from "../../../lib/quickstartSnippets";
import AppButton from "../../common/AppButton.vue";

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
  <div class="space-y-3 px-4 py-6 lg:px-6">
    <div class="flex flex-wrap items-end justify-between gap-3">
      <div>
        <h2 class="text-sm font-bold text-slate-950">Quickstart &amp; Integrasi SDK</h2>
        <p class="text-xs text-slate-600">
          Aktivasi online di <code class="font-mono">/v1/licenses/activate</code> lalu verifikasi
          Ed25519 offline.
        </p>
      </div>
      <AppButton
        variant="secondary"
        size="sm"
        @click="emit('copy', code, `Snippet ${activeTabMeta.label}`)"
      >
        Salin
      </AppButton>
    </div>
    <div class="flex snap-x snap-mandatory gap-1.5 overflow-x-auto pb-1">
      <AppButton
        v-for="tab in QUICKSTART_TABS"
        :key="tab.id"
        :variant="activeLang === tab.id ? 'accent' : 'secondary'"
        size="sm"
        class="shrink-0 snap-start"
        @click="activeLang = tab.id"
      >
        {{ tab.label }}
      </AppButton>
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
