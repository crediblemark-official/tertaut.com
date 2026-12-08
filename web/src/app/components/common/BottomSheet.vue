<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";
import AppIcon from "../AppIcon.vue";

const props = withDefaults(
  defineProps<{
    open: boolean;
    title?: string;
    maxWidth?: "md" | "lg" | "3xl";
  }>(),
  {
    maxWidth: "md",
  }
);

const emit = defineEmits<{
  close: [];
}>();

const touchStartY = ref<number | null>(null);
const dragOffsetY = ref(0);

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape" && props.open) {
    emit("close");
  }
}

function onTouchStart(e: TouchEvent) {
  touchStartY.value = e.touches[0]?.clientY ?? null;
  dragOffsetY.value = 0;
}

function onTouchMove(e: TouchEvent) {
  if (touchStartY.value === null) return;
  const dy = (e.touches[0]?.clientY ?? 0) - touchStartY.value;
  if (dy > 0) dragOffsetY.value = dy;
}

function onTouchEnd() {
  if (dragOffsetY.value > 80) {
    emit("close");
  }
  touchStartY.value = null;
  dragOffsetY.value = 0;
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <Transition name="wa-modal">
    <div
      v-if="open"
      role="dialog"
      aria-modal="true"
      :aria-label="title || 'Dialog'"
      @click.self="emit('close')"
      class="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/50 p-4 backdrop-blur-xs max-sm:items-end max-sm:p-0"
    >
      <div
        :style="dragOffsetY > 0 ? { transform: `translateY(${dragOffsetY}px)` } : undefined"
        :class="[
          'wa-modal-panel flex max-h-[92vh] w-full flex-col overflow-hidden rounded-none border-2 border-slate-950 bg-surface wa-dialog-offset transition-transform duration-150 max-sm:border-x-0 max-sm:border-b-0 max-sm:shadow-none max-sm:pb-[env(safe-area-inset-bottom)]',
          maxWidth === '3xl' ? 'max-w-3xl' : maxWidth === 'lg' ? 'max-w-lg' : 'max-w-md',
        ]"
      >
        <!-- Mobile drag handle -->
        <div
          class="flex shrink-0 justify-center pt-2.5 pb-1 sm:hidden"
          @touchstart.passive="onTouchStart"
          @touchmove.passive="onTouchMove"
          @touchend="onTouchEnd"
        >
          <span class="h-1 w-10 bg-slate-950"></span>
        </div>

        <div
          v-if="title || $slots.header"
          class="flex shrink-0 items-center justify-between border-b-2 border-slate-950 bg-slate-50 px-5 py-3"
        >
          <slot name="header">
            <h3 class="text-sm font-extrabold tracking-tight text-slate-950">{{ title }}</h3>
          </slot>
          <button
            type="button"
            @click="emit('close')"
            aria-label="Tutup dialog"
            class="inline-flex min-h-[44px] min-w-[44px] -mr-2 items-center justify-center rounded-none text-slate-700 transition hover:bg-slate-200 hover:text-slate-950 sm:min-h-[36px] sm:min-w-[36px]"
          >
            <AppIcon name="close" :size="16" />
          </button>
        </div>

        <div class="min-h-0 flex-1 overflow-y-auto">
          <slot />
        </div>
      </div>
    </div>
  </Transition>
</template>
