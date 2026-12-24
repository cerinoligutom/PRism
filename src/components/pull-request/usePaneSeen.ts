import { onBeforeUnmount, onMounted, watch } from "vue";

import type { Ask, PullRequestKey } from "@/api/types";
import { isConversationAsk } from "@/lib/pullRequestAsks";

export interface PaneSeenOptions {
  readonly getKey: () => PullRequestKey;
  readonly getAsks: () => readonly Ask[];
  readonly markSeen: (key: PullRequestKey, asks: readonly string[]) => Promise<unknown>;
  readonly getRoot: () => HTMLElement | null;
  readonly delayMs?: number;
}

export interface PaneSeenController {
  /** Registers the element to watch for each conversation ask. */
  setTargets(targets: ReadonlyMap<string, Element>): void;
  /** Stops every timer and observer. */
  stop(): void;
}

interface TargetEntry {
  readonly el: Element;
  visible: boolean;
}

/**
 * Marks asks seen after the pane has had them on screen for a second:
 * one second from opening for notices, and one second of visibility for the
 * last comment of a conversation. Nothing is marked while the window is
 * blurred. Several asks that finish together go in one markSeen call.
 */
export function usePaneSeen(options: PaneSeenOptions): PaneSeenController {
  const delay = options.delayMs ?? 1000;
  const asks = new Map<string, Ask>();
  const noticeKeys = new Set<string>();
  const timers = new Map<string, number>();
  const targets = new Map<string, TargetEntry>();
  const elementKeys = new Map<Element, string>();
  const requested = new Set<string>();
  const pending = new Set<string>();
  let focused = typeof document === "undefined" ? true : document.hasFocus();
  let observer: IntersectionObserver | null = null;
  let flushTimer: number | null = null;
  let stopped = false;

  function clearTimer(key: string): void {
    const handle = timers.get(key);
    if (handle !== undefined) {
      window.clearTimeout(handle);
      timers.delete(key);
    }
  }

  function startTimer(key: string): void {
    if (!focused || stopped || requested.has(key) || timers.has(key)) return;
    const handle = window.setTimeout(() => {
      timers.delete(key);
      queueSeen(key);
    }, delay);
    timers.set(key, handle);
  }

  function flush(): void {
    flushTimer = null;
    if (stopped || pending.size === 0) return;
    if (!focused) return;
    const keys = [...pending];
    pending.clear();
    void Promise.resolve(options.markSeen(options.getKey(), keys)).catch(() => undefined);
  }

  function queueSeen(key: string): void {
    if (requested.has(key)) return;
    requested.add(key);
    noticeKeys.delete(key);
    pending.add(key);
    if (flushTimer === null) flushTimer = window.setTimeout(flush, 0);
  }

  function updateAsks(): void {
    asks.clear();
    for (const ask of options.getAsks()) asks.set(ask.key, ask);
  }

  function askWantsSeen(key: string): boolean {
    const ask = asks.get(key);
    if (ask === undefined || requested.has(key) || !ask.is_new) return false;
    return isConversationAsk(ask);
  }

  function syncNoticeTimers(): void {
    const wanted = new Set<string>();
    for (const ask of asks.values()) {
      if (!isConversationAsk(ask) && ask.is_new && !requested.has(ask.key)) {
        wanted.add(ask.key);
      }
    }
    for (const key of [...noticeKeys]) {
      if (!wanted.has(key)) {
        noticeKeys.delete(key);
        clearTimer(key);
      }
    }
    for (const key of wanted) {
      noticeKeys.add(key);
      if (focused) startTimer(key);
      else clearTimer(key);
    }
  }

  function syncConversationTimers(): void {
    for (const [key, entry] of targets) {
      if (entry.visible && askWantsSeen(key)) startTimer(key);
      else clearTimer(key);
    }
  }

  function syncAll(): void {
    updateAsks();
    syncNoticeTimers();
    syncConversationTimers();
  }

  function ensureObserver(): IntersectionObserver | null {
    if (observer !== null) return observer;
    if (typeof IntersectionObserver === "undefined") return null;
    observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          const key = elementKeys.get(entry.target);
          if (key === undefined) continue;
          const target = targets.get(key);
          if (target === undefined) continue;
          target.visible = entry.isIntersecting;
          if (target.visible && focused && askWantsSeen(key)) startTimer(key);
          else clearTimer(key);
        }
      },
      { root: options.getRoot(), threshold: 0 },
    );
    for (const entry of targets.values()) observer.observe(entry.el);
    return observer;
  }

  function setTargets(next: ReadonlyMap<string, Element>): void {
    for (const [key, entry] of [...targets]) {
      const nextEl = next.get(key);
      if (nextEl === entry.el) continue;
      observer?.unobserve(entry.el);
      elementKeys.delete(entry.el);
      targets.delete(key);
      clearTimer(key);
    }
    for (const [key, el] of next) {
      if (targets.has(key)) continue;
      const visible = typeof IntersectionObserver === "undefined";
      targets.set(key, { el, visible });
      elementKeys.set(el, key);
      ensureObserver()?.observe(el);
    }
    syncAll();
  }

  function pause(): void {
    focused = false;
    for (const handle of timers.values()) window.clearTimeout(handle);
    timers.clear();
    if (flushTimer !== null) {
      window.clearTimeout(flushTimer);
      flushTimer = null;
    }
    for (const key of pending) requested.delete(key);
    pending.clear();
  }

  function resume(): void {
    focused = true;
    syncNoticeTimers();
    syncConversationTimers();
  }

  function onFocus(): void {
    if (!focused) resume();
  }

  function onBlur(): void {
    if (focused) pause();
  }

  function stop(): void {
    stopped = true;
    pause();
    observer?.disconnect();
    observer = null;
    targets.clear();
    elementKeys.clear();
  }

  watch(
    () => options.getAsks(),
    () => {
      syncAll();
    },
    { immediate: true, flush: "post" },
  );

  onMounted(() => {
    window.addEventListener("focus", onFocus);
    window.addEventListener("blur", onBlur);
    focused = document.hasFocus();
    syncAll();
  });

  onBeforeUnmount(() => {
    window.removeEventListener("focus", onFocus);
    window.removeEventListener("blur", onBlur);
    stop();
  });

  return { setTargets, stop };
}
