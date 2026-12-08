import { readonly, ref } from "vue";

export interface ToastState {
  message: string;
  variant: "info" | "error" | "success";
  undoLabel?: string;
  onUndo?: () => void;
}

const currentToast = ref<ToastState | null>(null);
let timer: ReturnType<typeof setTimeout> | null = null;

export function useToast() {
  function dismiss() {
    if (timer) {
      clearTimeout(timer);
      timer = null;
    }
    currentToast.value = null;
  }

  function show(
    message: string,
    variant: ToastState["variant"] = "info",
    options?: { undoLabel?: string; onUndo?: () => void; durationMs?: number }
  ) {
    dismiss();
    currentToast.value = {
      message,
      variant,
      undoLabel: options?.undoLabel,
      onUndo: options?.onUndo,
    };
    timer = setTimeout(() => {
      currentToast.value = null;
      timer = null;
    }, options?.durationMs ?? 4500);
  }

  return {
    toast: readonly(currentToast),
    show,
    dismiss,
  };
}
