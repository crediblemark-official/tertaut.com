<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useI18n } from "../../../composables/useI18n";
import { apiJson } from "../../../lib/api";
import AppIcon from "../../AppIcon.vue";
import AppBadge from "../../common/AppBadge.vue";

const { t } = useI18n();
const isAdmin = ref(false);

onMounted(async () => {
  try {
    const res = await apiJson<{ isAdmin?: boolean }>("/v1/admin/me");
    isAdmin.value = Boolean(res?.isAdmin);
  } catch {
    isAdmin.value = false;
  }
});

const props = defineProps<{
  engineHealth?: { ok: boolean; version?: string; sandboxMode?: boolean } | null;
  userEmail?: string;
  productEnvMode?: "live" | "test" | null;
}>();

const handleLabel = computed(() => {
  const email = (props.userEmail || "").trim();
  return email.includes("@") ? `/@${email.split("@")[0]}` : "/@vendor";
});
</script>

<template>
  <div class="flex items-center justify-between gap-3 bg-surface px-4 py-2.5 lg:px-6">
    <div
      class="flex min-w-0 flex-1 flex-nowrap items-center gap-2.5 overflow-x-auto whitespace-nowrap"
    >
      <span
        class="inline-flex shrink-0 items-center gap-2 font-mono text-xs font-extrabold text-slate-950"
      >
        <span
          class="h-2.5 w-2.5 shrink-0 border border-slate-950"
          :class="engineHealth?.ok ? 'bg-emerald-500' : 'bg-slate-400'"
        ></span>
        <span>{{ handleLabel }}</span>
      </span>
      <span
        class="shrink-0 border-2 border-slate-950 bg-slate-100 px-2 py-0.5 font-mono text-[10px] font-bold text-slate-950"
      >
        {{ engineHealth?.ok ? `Rust Engine v${engineHealth.version || "3"}` : "Memeriksa..." }}
      </span>
      <AppBadge v-if="productEnvMode === 'test'" tone="warning" class="shrink-0"
        >mode test</AppBadge
      >
      <AppBadge v-else-if="productEnvMode === 'live'" tone="success" class="shrink-0"
        >mode live</AppBadge
      >
      <AppBadge v-else-if="engineHealth?.sandboxMode" tone="warning" class="shrink-0"
        >sandbox server</AppBadge
      >
    </div>

    <div class="hidden items-center gap-2 text-xs font-bold sm:flex">
      <a
        v-if="isAdmin"
        href="/admin/"
        class="inline-flex items-center gap-1.5 border-2 border-slate-950 bg-amber-400 px-2.5 py-1 text-slate-950 wa-btn-neo transition hover:bg-amber-300"
      >
        <AppIcon name="shield" :size="13" />
        <span>{{ t("nav.adminPanel") }}</span>
      </a>
      <a
        href="/portal/"
        target="_blank"
        class="inline-flex items-center gap-1.5 border-2 border-slate-950 bg-surface px-2.5 py-1 text-slate-950 wa-btn-neo transition hover:bg-slate-50"
      >
        <AppIcon name="globe" :size="13" />
        <span>{{ t("siteHeader.portal") }}</span>
      </a>
      <a
        href="/docs/"
        target="_blank"
        class="inline-flex items-center gap-1.5 border-2 border-slate-950 bg-surface px-2.5 py-1 text-slate-950 wa-btn-neo transition hover:bg-slate-50"
      >
        <AppIcon name="terminal" :size="13" />
        <span>{{ t("siteHeader.docs") }}</span>
      </a>
    </div>
  </div>
</template>
