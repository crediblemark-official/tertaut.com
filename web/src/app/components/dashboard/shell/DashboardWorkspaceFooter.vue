<script setup lang="ts">
import { useI18n } from "../../../composables/useI18n";
import NavStatusIcon from "./NavStatusIcon.vue";

const { t } = useI18n();
</script>

<template>
  <footer
    class="hidden border-t-2 border-slate-950 bg-surface px-4 py-2.5 font-mono text-[11px] text-slate-700 md:sticky md:bottom-0 md:z-20 md:block lg:px-6"
  >
    <div class="flex flex-wrap items-center gap-x-5 gap-y-2">
      <span class="font-extrabold uppercase text-slate-950">{{ t("shell.legend") }}</span>
      <span class="inline-flex items-center gap-1.5">
        <NavStatusIcon :badge="t('shell.optionalBadge')" />
        <span>{{ t("shell.optionalDesc") }}</span>
      </span>
      <span class="inline-flex items-center gap-1.5">
        <NavStatusIcon :badge="t('shell.labBadge')" />
        <span>{{ t("shell.labDesc") }}</span>
      </span>
    </div>
  </footer>
</template>
