import { computed, ref, type ComputedRef } from "vue";
import { tryOnScopeDispose, useIntervalFn, useTimestamp } from "@vueuse/core";

const nowMs = useTimestamp({
  scheduler: (tick) => useIntervalFn(tick, 60_000),
});

const nowSecondsRef: ComputedRef<number> = computed(() =>
  Math.floor(nowMs.value / 1000),
);

/** Shared unix-seconds clock for labels that only change by the minute. */
export function useNowSeconds(): ComputedRef<number> {
  return nowSecondsRef;
}

const fastNowMs = ref(Date.now());
let fastUsers = 0;
let fastTimer: number | null = null;

function startFastTimer(): void {
  if (fastTimer !== null) return;
  fastTimer = window.setInterval(() => {
    fastNowMs.value = Date.now();
  }, 1000);
}

function stopFastTimer(): void {
  if (fastTimer === null) return;
  window.clearInterval(fastTimer);
  fastTimer = null;
}

/** Shared unix-seconds clock ticking every second, running only while used. */
export function useNowEverySecond(): ComputedRef<number> {
  fastUsers += 1;
  fastNowMs.value = Date.now();
  startFastTimer();
  let released = false;
  tryOnScopeDispose(() => {
    if (released) return;
    released = true;
    fastUsers -= 1;
    if (fastUsers === 0) stopFastTimer();
  });
  return computed(() => Math.floor(fastNowMs.value / 1000));
}
