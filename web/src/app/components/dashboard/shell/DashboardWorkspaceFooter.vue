<script setup lang="ts">
import NavStatusIcon from "./NavStatusIcon.vue";
</script>

<template>
  <footer
    class="hidden border-t-2 border-slate-950 bg-surface px-4 py-2.5 font-mono text-[11px] text-slate-700 md:sticky md:bottom-0 md:z-20 md:block lg:px-6"
  >
    <div class="flex flex-wrap items-center gap-x-5 gap-y-2">
      <span class="font-extrabold uppercase text-slate-950">Keterangan:</span>
      <span class="inline-flex items-center gap-1.5">
        <NavStatusIcon badge="OPSIONAL" />
        <span>Opsional — Fitur tambahan sesuai kebutuhan produk</span>
      </span>
      <span class="inline-flex items-center gap-1.5">
        <NavStatusIcon badge="LAB" />
        <span>Lab — Eksperimental enterprise</span>
      </span>
    </div>
  </footer>
</template>
