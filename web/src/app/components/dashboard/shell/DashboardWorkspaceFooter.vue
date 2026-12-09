<script setup lang="ts">
import NavStatusIcon from "./NavStatusIcon.vue";
</script>

<template>
  <footer
    class="border-t-2 border-slate-950 bg-surface px-4 py-2.5 pb-[calc(4.25rem+env(safe-area-inset-bottom))] font-mono text-[11px] text-slate-700 lg:sticky lg:bottom-0 lg:z-20 lg:px-6 lg:py-2.5"
  >
    <div class="flex flex-wrap items-center gap-x-5 gap-y-2">
      <span class="font-extrabold uppercase text-slate-950">Keterangan:</span>
      <span class="inline-flex items-center gap-1.5">
        <NavStatusIcon badge="OPSIONAL" />
        <span>Opsional — Fitur tambahan sesuai kebutuhan produk</span>
      </span>
      <span class="inline-flex items-center gap-1.5">
        <NavStatusIcon badge="BETA" />
        <span>Beta — Fitur aktif dalam penyempurnaan</span>
      </span>
      <span class="inline-flex items-center gap-1.5">
        <NavStatusIcon badge="LAB" />
        <span>Lab — Eksperimental enterprise</span>
      </span>
    </div>
  </footer>
</template>
