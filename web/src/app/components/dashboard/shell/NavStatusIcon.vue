<script setup lang="ts">
import { computed } from "vue";
import AppIcon from "../../AppIcon.vue";

const props = defineProps<{
  badge: string | number;
}>();

const meta = computed(() => {
  const key = String(props.badge).toUpperCase();
  if (key === "BETA") {
    return {
      icon: "zap" as const,
      title: "Beta — Fitur aktif dalam penyempurnaan",
      cls: "bg-amber-300 text-slate-950",
    };
  }
  if (key === "LAB") {
    return {
      icon: "terminal" as const,
      title: "Lab — Fitur eksperimental enterprise",
      cls: "bg-indigo-100 text-indigo-950",
    };
  }
  return {
    icon: "sliders" as const,
    title: "Opsional — Fitur tambahan sesuai kebutuhan",
    cls: "bg-slate-100 text-slate-800",
  };
});
</script>

<template>
  <span
    :title="meta.title"
    :aria-label="meta.title"
    :class="meta.cls"
    class="inline-flex h-5 w-5 shrink-0 items-center justify-center border border-slate-950"
  >
    <AppIcon :name="meta.icon" :size="11" />
  </span>
</template>
