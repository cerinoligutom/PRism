import { flushPromises } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";

import type {
  Account,
  HistoryStatus,
  SyncProblem,
  SyncStatus,
  WorkSpan,
  WorkStats,
} from "@/api/types";
import { emptyWorkStats } from "@/lib/workStats";
import { useAccountsStore } from "./accounts";
import { useSyncStore } from "./sync";
import { useToastStore } from "./toast";
import { useWorkStore } from "./work";

const backendMock = vi.hoisted(() => ({
  getWorkStats:
    vi.fn<(accountId: number | null, span: WorkSpan) => Promise<WorkStats>>(),
  loadHistory: vi.fn<(since: number) => Promise<void>>(),
  getHistoryStatus: vi.fn<() => Promise<HistoryStatus[]>>(),
  on: vi.fn<(name: string, handler: (payload: unknown) => void) => () => void>(),
}));

const clockMock = vi.hoisted(() => ({
  current: null as { value: number } | null,
}));

vi.mock("@/api", () => ({ backend: backendMock }));
vi.mock("@/composables/useNowSeconds", async () => {
  const { ref } = await import("vue");
  const clock = ref(0);
  clockMock.current = clock;
  return { useNowSeconds: () => clock };
});

const ACCOUNTS: Account[] = [
  { id: 1, login: "ada", label: "Personal", avatar_url: null, scopes: [] },
  { id: 2, login: "ben-okafor", label: "Work", avatar_url: null, scopes: [] },
];

const handlers = new Map<string, (payload: unknown) => void>();
const openStores: Array<{ stop: () => void }> = [];

function newStore(): ReturnType<typeof useWorkStore> {
  const store = useWorkStore();
  openStores.push(store);
  return store;
}

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  let reject: (reason: unknown) => void = () => undefined;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

function clock(): { value: number } {
  if (clockMock.current === null) throw new Error("missing clock");
  return clockMock.current;
}

function status(overrides: Partial<HistoryStatus> = {}): HistoryStatus {
  return {
    account_id: 1,
    known_since: 0,
    refreshed_at: null,
    progress: null,
    problem: null,
    ...overrides,
  };
}

function syncStatus(accountId: number, problem: SyncProblem | null): SyncStatus {
  return {
    account_id: accountId,
    phase: "waiting",
    progress: null,
    last_synced_at: null,
    next_sync_at: null,
    problem,
    unreadable: [],
    budget: null,
  };
}

function sampleStats(span: WorkSpan, merged = 1): WorkStats {
  const stats = emptyWorkStats(span);
  return { ...stats, now: { ...stats.now, merged } };
}

function emitHistory(statuses: readonly HistoryStatus[]): void {
  handlers.get("history-changed")?.(statuses);
}

function emitInbox(): void {
  handlers.get("inbox-changed")?.({ revision: 2 });
}

async function settle(): Promise<void> {
  await nextTick();
  await flushPromises();
}

describe("work store", () => {
  beforeEach(async () => {
    vi.clearAllMocks();
    vi.useFakeTimers({
      toFake: ["Date", "setTimeout", "clearTimeout"],
      now: new Date("2026-12-24T09:00:00Z"),
    });
    window.localStorage.clear();
    handlers.clear();
    setActivePinia(createPinia());
    if (clockMock.current === null) throw new Error("missing clock");
    clockMock.current.value = Math.floor(Date.now() / 1000);
    backendMock.getHistoryStatus.mockResolvedValue([status()]);
    backendMock.loadHistory.mockResolvedValue(undefined);
    backendMock.getWorkStats.mockImplementation((_accountId, span) =>
      Promise.resolve(sampleStats(span)),
    );
    backendMock.on.mockImplementation((name, handler) => {
      handlers.set(name, handler);
      return () => {
        handlers.delete(name);
      };
    });
    const accounts = useAccountsStore();
    accounts.accounts = ACCOUNTS;
    accounts.selectedId = null;
  });

  afterEach(() => {
    while (openStores.length > 0) openStores.pop()?.stop();
    vi.useRealTimers();
  });

  it("starts on month, remembers the range and loads everything", async () => {
    const store = newStore();
    expect(store.range).toBe("month");
    store.setRange("quarter");
    expect(window.localStorage.getItem("prism:stats:range")).toBe("quarter");
    setActivePinia(createPinia());
    expect(newStore().range).toBe("quarter");

    const fresh = newStore();
    fresh.start();
    await settle();
    expect(backendMock.getHistoryStatus).toHaveBeenCalledOnce();
    expect(backendMock.loadHistory).toHaveBeenCalledWith(fresh.span.previous_from);
    expect(backendMock.getWorkStats).toHaveBeenCalledOnce();
    expect(backendMock.getWorkStats.mock.calls[0]?.[0]).toBeNull();
    expect(fresh.shown?.range).toBe("quarter");
    expect(fresh.shown?.span).toEqual(fresh.span);
    expect(fresh.shown?.stats.now.merged).toBe(1);
  });

  it("throws away an answer for an older question", async () => {
    const month = deferred<WorkStats>();
    const week = deferred<WorkStats>();
    backendMock.getWorkStats.mockImplementation((_accountId, span) =>
      span.edges.length === 8 ? week.promise : month.promise,
    );
    const store = newStore();
    store.start();
    await settle();
    store.setRange("week");
    await settle();
    expect(backendMock.getWorkStats).toHaveBeenCalledTimes(2);
    month.resolve(sampleStats(store.span, 9));
    await settle();
    expect(store.shown).toBeNull();
    week.resolve(sampleStats(store.span, 3));
    await settle();
    expect(store.shown?.range).toBe("week");
    expect(store.shown?.stats.now.merged).toBe(3);
    expect(store.shown?.span.edges).toHaveLength(8);
  });

  it("throttles history-changed to once a second and once after the last", async () => {
    const store = newStore();
    store.start();
    await settle();
    const initial = backendMock.getWorkStats.mock.calls.length;
    const first = [status({ known_since: 100 })];
    const last = [status({ known_since: 400 })];
    emitHistory(first);
    emitHistory([status({ known_since: 200 })]);
    emitHistory([status({ known_since: 300 })]);
    emitHistory(last);
    await settle();
    expect(backendMock.getWorkStats).toHaveBeenCalledTimes(initial + 1);
    expect(store.statuses).toEqual(last);
    vi.advanceTimersByTime(999);
    await settle();
    expect(backendMock.getWorkStats).toHaveBeenCalledTimes(initial + 1);
    vi.advanceTimersByTime(1);
    await settle();
    expect(backendMock.getWorkStats).toHaveBeenCalledTimes(initial + 2);
    expect(store.shown?.knownSince).toBe(400);
  });

  it("asks again when the day changes", async () => {
    const store = newStore();
    store.start();
    await settle();
    const firstSpan = store.span;
    backendMock.getHistoryStatus.mockClear();
    backendMock.loadHistory.mockClear();
    backendMock.getWorkStats.mockClear();
    const nextMidnight = (firstSpan.edges.at(-1) ?? 0) + 60;
    clock().value = nextMidnight;
    await settle();
    expect(store.span.edges[0]).toBeGreaterThan(firstSpan.edges[0] ?? 0);
    expect(backendMock.getHistoryStatus).toHaveBeenCalledOnce();
    expect(backendMock.loadHistory).toHaveBeenCalledWith(store.span.previous_from);
    expect(backendMock.getWorkStats).toHaveBeenCalledOnce();
    expect(store.shown?.span).toEqual(store.span);
  });

  it("asks everything again for a new range but only the stats for an account", async () => {
    const store = newStore();
    store.start();
    await settle();
    backendMock.getHistoryStatus.mockClear();
    backendMock.loadHistory.mockClear();
    backendMock.getWorkStats.mockClear();

    store.setRange("week");
    await settle();
    expect(backendMock.getHistoryStatus).toHaveBeenCalledOnce();
    expect(backendMock.loadHistory).toHaveBeenCalledWith(store.span.previous_from);
    expect(backendMock.getWorkStats).toHaveBeenCalledOnce();

    backendMock.getHistoryStatus.mockClear();
    backendMock.loadHistory.mockClear();
    backendMock.getWorkStats.mockClear();
    useAccountsStore().select(2);
    await settle();
    expect(backendMock.getHistoryStatus).not.toHaveBeenCalled();
    expect(backendMock.loadHistory).not.toHaveBeenCalled();
    expect(backendMock.getWorkStats).toHaveBeenCalledOnce();
    expect(backendMock.getWorkStats.mock.calls[0]?.[0]).toBe(2);
  });

  it("reloads history on inbox-changed and on retry", async () => {
    const store = newStore();
    store.start();
    await settle();
    backendMock.loadHistory.mockClear();
    emitInbox();
    await settle();
    expect(backendMock.loadHistory).toHaveBeenCalledWith(store.span.previous_from);
    backendMock.loadHistory.mockClear();
    store.retryHistory();
    await settle();
    expect(backendMock.loadHistory).toHaveBeenCalledWith(store.span.previous_from);
  });

  it("reloads history once an account can sync again, even when its inbox didn't change", async () => {
    const sync = useSyncStore();
    const store = newStore();
    sync.statuses = [syncStatus(1, "signed_out"), syncStatus(2, null)];
    store.start();
    await settle();
    backendMock.loadHistory.mockClear();

    sync.statuses = [syncStatus(1, "signed_out"), syncStatus(2, "offline")];
    await settle();
    expect(backendMock.loadHistory).not.toHaveBeenCalled();

    sync.statuses = [syncStatus(1, "signed_out"), syncStatus(2, null)];
    await settle();
    expect(backendMock.loadHistory).toHaveBeenCalledExactlyOnceWith(store.span.previous_from);
  });

  it("shows the failure toast once until stats work again", async () => {
    const toast = useToastStore();
    const show = vi.spyOn(toast, "show");
    let calls = 0;
    const store = newStore();
    backendMock.getWorkStats.mockImplementation((_accountId, span) => {
      calls += 1;
      if (calls === 2) return Promise.resolve(sampleStats(span));
      return Promise.reject(new Error("no"));
    });
    store.start();
    await settle();
    expect(show).toHaveBeenCalledTimes(1);
    expect(show).toHaveBeenLastCalledWith("Couldn't load your stats.", { variant: "danger" });
    expect(store.shown).toBeNull();

    store.setRange("week");
    await settle();
    expect(store.shown?.range).toBe("week");

    store.setRange("quarter");
    await settle();
    expect(show).toHaveBeenCalledTimes(2);
  });

  it("ends everything on stop, including a pending throttle and an old answer", async () => {
    const store = newStore();
    store.start();
    await settle();
    const pending = deferred<WorkStats>();
    backendMock.getWorkStats.mockReturnValue(pending.promise);
    emitHistory([status()]);
    await settle();
    store.stop();
    backendMock.getWorkStats.mockClear();
    backendMock.loadHistory.mockClear();
    backendMock.getHistoryStatus.mockClear();
    emitHistory([status({ known_since: 5 })]);
    emitInbox();
    useAccountsStore().select(2);
    vi.advanceTimersByTime(5000);
    await settle();
    expect(backendMock.getWorkStats).not.toHaveBeenCalled();
    expect(backendMock.loadHistory).not.toHaveBeenCalled();
    expect(backendMock.getHistoryStatus).not.toHaveBeenCalled();
    pending.resolve(sampleStats(store.span, 7));
    await settle();
    expect(store.shown?.stats.now.merged).toBe(1);

    store.start();
    await settle();
    expect(backendMock.getWorkStats).toHaveBeenCalledOnce();
  });

  it("marks coverage and comparison from the selected account", async () => {
    const store = newStore();
    backendMock.getHistoryStatus.mockResolvedValue([
      status({ account_id: 1, known_since: 0 }),
      status({ account_id: 2, known_since: null }),
    ]);
    useAccountsStore().selectedId = 1;
    store.start();
    await settle();
    expect(store.shown?.knownSince).toBe(0);
    expect(store.covered).toBe(true);
    expect(store.compared).toBe(true);
    useAccountsStore().select(2);
    await settle();
    expect(store.shown?.knownSince).toBeNull();
    expect(store.covered).toBe(false);
    expect(store.compared).toBe(false);
  });

  it("marks a time as covered only once its numbers are there", async () => {
    backendMock.getHistoryStatus.mockResolvedValue([status({ known_since: null })]);
    const store = newStore();
    store.start();
    await settle();
    const answer = deferred<WorkStats>();
    backendMock.getWorkStats.mockReturnValue(answer.promise);

    emitHistory([status({ known_since: 0 })]);
    await settle();
    expect(store.covered).toBe(false);
    expect(store.compared).toBe(false);

    answer.resolve(sampleStats(store.span, 5));
    await settle();
    expect(store.covered).toBe(true);
    expect(store.compared).toBe(true);
  });
});
