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

const PLAIN_DURATION_MS = 4000;
const ACTION_DURATION_MS = 8000;
const MAX_VISIBLE = 4;

export const useToastStore = defineStore("toast", () => {
  const toasts = ref<readonly Toast[]>([]);
  const leftMs = new Map<string, number>();

  function makeId(): string {
    return `t-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
  }

  function remove(id: string): void {
    leftMs.delete(id);
    toasts.value = toasts.value.filter((toast) => toast.id !== id);
  }

  function show(message: string, options: ToastOptions = {}): string {
    // One with an action stays: it can be the only way back for a different change.
    for (const toast of toasts.value) {
      if (toast.message === message && toast.action === undefined) remove(toast.id);
    }
    const id = makeId();
    const duration =
      options.duration ??
      (options.action === undefined ? PLAIN_DURATION_MS : ACTION_DURATION_MS);
    const toast: Toast = {
      id,
      message,
      variant: options.variant ?? "info",
      duration,
      ...(options.action === undefined ? {} : { action: options.action }),
    };
    const next = toasts.value.slice();
    while (next.length >= MAX_VISIBLE) {
      const dropped = next.shift();
      if (dropped !== undefined) dismiss(dropped.id);
    }
    next.push(toast);
    toasts.value = next;
    if (toast.duration > 0) leftMs.set(id, toast.duration);
    return id;
  }

  function dismiss(id: string): void {
    remove(id);
  }

  function clear(): void {
    leftMs.clear();
    toasts.value = [];
  }

  function countDown(elapsed: number): void {
    const expired = new Set<string>();
    for (const toast of toasts.value) {
      const left = leftMs.get(toast.id);
      if (left === undefined) continue;
      const next = left - elapsed;
      if (next <= 0) {
        leftMs.delete(toast.id);
        expired.add(toast.id);
      } else {
        leftMs.set(toast.id, next);
      }
    }
    if (expired.size > 0) {
      toasts.value = toasts.value.filter((toast) => !expired.has(toast.id));
    }
  }

  function runAction(id: string): boolean {
    const toast = toasts.value.find((item) => item.id === id);
    if (toast?.action === undefined) return false;
    dismiss(id);
    toast.action.run();
    return true;
  }

  /** Runs the action on the newest toast that has one. */
  function runLatestAction(): boolean {
    for (let index = toasts.value.length - 1; index >= 0; index -= 1) {
      const toast = toasts.value[index];
      if (toast?.action !== undefined) return runAction(toast.id);
    }
    return false;
  }

  return {
    toasts,
    show,
    dismiss,
    clear,
    countDown,
    runAction,
    runLatestAction,
  };
});
