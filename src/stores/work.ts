import { useThrottleFn } from "@vueuse/core";
import { defineStore } from "pinia";
import { computed, ref, shallowRef, watch, type WatchStopHandle } from "vue";

import { backend } from "@/api";
import type { HistoryStatus, WorkSpan, WorkStats } from "@/api/types";
import { useNowSeconds } from "@/composables/useNowSeconds";
import {
  historyCompared,
  historyCovered,
  knownSince as latestKnownSince,
} from "@/lib/workStats";
import { isWorkRange, startOfDay, workSpan, type WorkRange } from "@/lib/workSpan";
import { useAccountsStore } from "@/stores/accounts";
import { useSyncStore } from "@/stores/sync";
import { useToastStore } from "@/stores/toast";

const RANGE_KEY = "prism:stats:range";

function readRange(): WorkRange {
  if (typeof window === "undefined") return "month";
  try {
    const raw = window.localStorage.getItem(RANGE_KEY);
    if (raw !== null && isWorkRange(raw)) return raw;
    return "month";
  } catch {
    return "month";
  }
}

function writeRange(range: WorkRange): void {
  if (typeof window === "undefined") return;
  try {
    window.localStorage.setItem(RANGE_KEY, range);
  } catch {
    // Storage may be off; the choice still holds for this session.
  }
}

export interface ShownWork {
  readonly stats: WorkStats;
  readonly range: WorkRange;
  readonly span: WorkSpan;
  /** PRism knew everything since then when it counted. */
  readonly knownSince: number | null;
}

export const useWorkStore = defineStore("work", () => {
  const accounts = useAccountsStore();
  const sync = useSyncStore();
  const toast = useToastStore();
  const now = useNowSeconds();

  const range = ref<WorkRange>(readRange());
  const todayStart = computed<number>(() => startOfDay(now.value));
  const span = computed<WorkSpan>(() => workSpan(range.value, todayStart.value));
  const shown = shallowRef<ShownWork | null>(null);
  const statuses = shallowRef<readonly HistoryStatus[]>([]);

  const knownSince = computed<number | null>(() =>
    latestKnownSince(statuses.value, accounts.selectedId),
  );
  const covered = computed<boolean>(
    () => shown.value !== null && historyCovered(shown.value.knownSince, shown.value.span),
  );
  const compared = computed<boolean>(
    () => shown.value !== null && historyCompared(shown.value.knownSince, shown.value.span),
  );

  let started = false;
  let active = false;
  let session = 0;
  let statsToken = 0;
  let statusToken = 0;
  let statsFailed = false;
  let stopHistory: (() => void) | null = null;
  let stopInbox: (() => void) | null = null;
  let stopSpanWatch: WatchStopHandle | null = null;
  let stopAccountWatch: WatchStopHandle | null = null;
  let stopSyncWatch: WatchStopHandle | null = null;
  let askStats: (() => void) | null = null;

  function questionKey(): string {
    return `${range.value}|${todayStart.value}|${accounts.selectedId ?? "all"}`;
  }

  async function refreshStatuses(): Promise<void> {
    const token = ++statusToken;
    try {
      const next = await backend.getHistoryStatus();
      if (!active || token !== statusToken) return;
      statuses.value = next;
    } catch {
      // The next history event brings the statuses again.
    }
  }

  async function requestHistory(since: number): Promise<void> {
    try {
      await backend.loadHistory(since);
    } catch {
      // The next status tells the page what went wrong.
    }
  }

  async function refreshStats(): Promise<void> {
    const token = ++statsToken;
    const askedRange = range.value;
    const askedSpan = span.value;
    const askedAccount = accounts.selectedId;
    const askedKnown = knownSince.value;
    const askedKey = questionKey();
    try {
      const stats = await backend.getWorkStats(askedAccount, askedSpan);
      if (!active || token !== statsToken || askedKey !== questionKey()) return;
      statsFailed = false;
      shown.value = {
        stats,
        range: askedRange,
        span: askedSpan,
        knownSince: askedKnown,
      };
    } catch {
      if (!active || token !== statsToken || askedKey !== questionKey()) return;
      if (statsFailed) return;
      statsFailed = true;
      toast.show("Couldn't load your stats.", { variant: "danger" });
    }
  }

  async function refreshAll(): Promise<void> {
    void requestHistory(span.value.previous_from);
    await refreshStatuses();
    if (active) await refreshStats();
  }

  function start(): void {
    if (started) return;
    started = true;
    active = true;
    session += 1;
    const currentSession = session;
    askStats = useThrottleFn(
      () => {
        if (!active || session !== currentSession) return;
        void refreshStats();
      },
      1000,
      true,
    );
    stopHistory = backend.on("history-changed", (next) => {
      if (!active) return;
      statusToken += 1;
      statuses.value = next;
      askStats?.();
    });
    stopInbox = backend.on("inbox-changed", () => {
      if (!active) return;
      void requestHistory(span.value.previous_from);
    });
    stopSpanWatch = watch(span, () => {
      if (!active) return;
      void refreshAll();
    });
    stopAccountWatch = watch(
      () => accounts.selectedId,
      () => {
        if (!active) return;
        void refreshStats();
      },
    );
    // The inbox may be the same after an outage, and then it says nothing.
    stopSyncWatch = watch(
      () => sync.statuses.filter((status) => status.problem !== null).length,
      (count, before) => {
        if (!active || count >= before) return;
        void requestHistory(span.value.previous_from);
      },
    );
    void refreshAll();
  }

  function stop(): void {
    if (!started) return;
    started = false;
    active = false;
    session += 1;
    statsToken += 1;
    statusToken += 1;
    stopHistory?.();
    stopHistory = null;
    stopInbox?.();
    stopInbox = null;
    stopSpanWatch?.();
    stopSpanWatch = null;
    stopAccountWatch?.();
    stopAccountWatch = null;
    stopSyncWatch?.();
    stopSyncWatch = null;
    askStats = null;
  }

  function setRange(next: WorkRange): void {
    range.value = next;
    writeRange(next);
  }

  function retryHistory(): void {
    void requestHistory(span.value.previous_from);
  }

  return {
    range,
    span,
    shown,
    statuses,
    covered,
    compared,
    start,
    stop,
    setRange,
    retryHistory,
  };
});
