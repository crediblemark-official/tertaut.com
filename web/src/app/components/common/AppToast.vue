<script setup lang="ts">
import { useToast } from "../../composables/useToast";
import AppIcon from "../AppIcon.vue";

const { toast, dismiss } = useToast();

function triggerUndo() {
  const fn = toast.value?.onUndo;
  dismiss();
  fn?.();
}
</script>

<template>
  <div
    v-if="toast"
    role="status"
    aria-live="polite"
    :class="[
      'fixed bottom-5 right-5 z-50 flex max-w-sm items-center gap-3 rounded-lg border px-4 py-2.5 text-xs font-semibold shadow-md max-sm:inset-x-4 max-sm:bottom-20 max-sm:right-auto max-sm:max-w-none',
      toast.variant === 'error'
        ? 'border-rose-700 bg-rose-600 text-white'
        : 'border-slate-800 bg-slate-950 text-white',
    ]"
  >
    <span
      class="h-2 w-2 shrink-0 rounded-full"
      :class="
        toast.variant === 'error'
          ? 'bg-amber-300'
          : toast.variant === 'success'
            ? 'bg-emerald-400'
            : 'bg-amber-400'
      "
    ></span>
    <span class="min-w-0 flex-1 truncate">{{ toast.message }}</span>
    <button
      v-if="toast.onUndo"
      type="button"
      @click="triggerUndo"
      class="shrink-0 rounded px-2 py-1 font-bold text-amber-300 hover:bg-white/10"
    >
      {{ toast.undoLabel || "Urungkan" }}
    </button>
    <button
      type="button"
      @click="dismiss"
      aria-label="Tutup notifikasi"
      class="shrink-0 rounded p-1 text-slate-300 hover:bg-white/10 hover:text-white"
    >
      <AppIcon name="close" :size="13" />
    </button>
  </div>
</template>
