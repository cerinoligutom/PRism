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
  const timers = new Map<string, number>();
  const deadlines = new Map<string, number>();
  const remaining = new Map<string, number>();
  let paused = false;

  function makeId(): string {
    return `t-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
  }

  function clearTimer(id: string): void {
    const handle = timers.get(id);
    if (handle !== undefined) {
      window.clearTimeout(handle);
      timers.delete(id);
    }
    deadlines.delete(id);
  }

  function remove(id: string): void {
    toasts.value = toasts.value.filter((toast) => toast.id !== id);
  }

  function schedule(id: string, delay: number): void {
    remaining.delete(id);
    const handle = window.setTimeout(() => {
      timers.delete(id);
      deadlines.delete(id);
      remove(id);
    }, delay);
    timers.set(id, handle);
    deadlines.set(id, Date.now() + delay);
  }

  function show(message: string, options: ToastOptions = {}): string {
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
    if (toast.duration > 0) {
      if (paused) remaining.set(id, toast.duration);
      else schedule(id, toast.duration);
    }
    return id;
  }

  function dismiss(id: string): void {
    clearTimer(id);
    remaining.delete(id);
    remove(id);
  }

  function clear(): void {
    for (const handle of timers.values()) window.clearTimeout(handle);
    timers.clear();
    deadlines.clear();
    remaining.clear();
    toasts.value = [];
  }

  function pause(): void {
    if (paused) return;
    paused = true;
    const now = Date.now();
    for (const [id, handle] of timers) {
      window.clearTimeout(handle);
      const deadline = deadlines.get(id);
      if (deadline !== undefined) remaining.set(id, Math.max(0, deadline - now));
    }
    timers.clear();
    deadlines.clear();
  }

  function resume(): void {
    if (!paused) return;
    paused = false;
    for (const toast of toasts.value) {
      const left = remaining.get(toast.id);
      if (left === undefined || toast.duration <= 0) continue;
      if (left <= 0) {
        dismiss(toast.id);
        continue;
      }
      schedule(toast.id, left);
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
    pause,
    resume,
    runAction,
    runLatestAction,
  };
});
