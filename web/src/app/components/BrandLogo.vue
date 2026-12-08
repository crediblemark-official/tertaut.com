<script setup lang="ts">
import AppBadge from "./common/AppBadge.vue";

withDefaults(
  defineProps<{
    size?: number;
    showWordmark?: boolean;
    badge?: string;
  }>(),
  {
    size: 30,
    showWordmark: true,
    badge: "",
  }
);
</script>

<template>
  <span class="inline-flex select-none items-center gap-2">
    <img
      v-if="showWordmark"
      src="/logo-full.svg"
      alt="Tertaut"
      :style="{ height: `${size + 4}px` }"
      class="w-auto shrink-0 select-none"
    />
    <img
      v-else
      src="/favicon.svg"
      alt="Tertaut"
      :width="size"
      :height="size"
      class="shrink-0 select-none"
    />
    <AppBadge v-if="badge" tone="warning">{{ badge }}</AppBadge>
  </span>
</template>
