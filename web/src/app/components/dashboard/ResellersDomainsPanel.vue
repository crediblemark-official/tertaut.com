<script setup lang="ts">
import DomainsSection from "./resellers/DomainsSection.vue";
import ResellersSection from "./resellers/ResellersSection.vue";

withDefaults(
  defineProps<{
    appId: string;
    resellers: any[];
    domains: any[];
    section?: "all" | "resellers" | "domains";
  }>(),
  { section: "all" }
);

const emit = defineEmits<{
  refresh: [];
  toast: [msg: string, variant?: "success" | "error"];
}>();
</script>

<template>
  <div class="divide-y divide-slate-200">
    <ResellersSection
      v-if="section === 'all' || section === 'resellers'"
      :appId="appId"
      :resellers="resellers"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
    <DomainsSection
      v-if="section === 'all' || section === 'domains'"
      :appId="appId"
      :domains="domains"
      @refresh="emit('refresh')"
      @toast="(m, v) => emit('toast', m, v)"
    />
  </div>
</template>
