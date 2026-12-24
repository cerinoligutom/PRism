import { defineStore } from "pinia";
import { ref } from "vue";

export type ToastVariant = "success" | "info" | "warning" | "danger";

export interface ToastAction {
  readonly label: string;
  readonly run: () => void;
}

export interface Toast {
  readonly id: string;
  readonly message: string;
  readonly variant: ToastVariant;
  /** Milliseconds before auto-dismiss. `0` = sticky (manual dismiss only). */
  readonly duration: number;
  readonly action?: ToastAction;
}

export interface ToastOptions {
  readonly variant?: ToastVariant;
  readonly duration?: number;
  readonly action?: ToastAction;
}

const DEFAULT_DURATION_MS = 3000;
const MAX_VISIBLE = 4;

export const useToastStore = defineStore("toast", () => {
  const toasts = ref<readonly Toast[]>([]);
  const timers = new Map<string, number>();

  function makeId(): string {
    return `t-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
  }

  function clearTimer(id: string): void {
    const handle = timers.get(id);
    if (handle !== undefined) {
      window.clearTimeout(handle);
      timers.delete(id);
    }
  }

  function show(message: string, options: ToastOptions = {}): string {
    const id = makeId();
    const toast: Toast = {
      id,
      message,
      variant: options.variant ?? "info",
      duration: options.duration ?? DEFAULT_DURATION_MS,
      ...(options.action === undefined ? {} : { action: options.action }),
    };
    const next = toasts.value.slice();
    while (next.length >= MAX_VISIBLE) {
      const dropped = next.shift();
      if (dropped !== undefined) clearTimer(dropped.id);
    }
    next.push(toast);
    toasts.value = next;
    if (toast.duration > 0) {
      const handle = window.setTimeout(() => dismiss(id), toast.duration);
      timers.set(id, handle);
    }
    return id;
  }

  function dismiss(id: string): void {
    clearTimer(id);
    toasts.value = toasts.value.filter((toast) => toast.id !== id);
  }

  function clear(): void {
    for (const handle of timers.values()) window.clearTimeout(handle);
    timers.clear();
    toasts.value = [];
  }

  return { toasts, show, dismiss, clear };
});
