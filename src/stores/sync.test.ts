import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { SyncStatus } from "@/api/types";

const backendMock = vi.hoisted(() => ({
  getSyncStatus: vi.fn<() => Promise<SyncStatus[]>>(),
  syncNow: vi.fn<() => Promise<void>>(),
  on: vi.fn<
    (
      name: string,
      handler: (payload: readonly SyncStatus[]) => void,
    ) => () => void
  >(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useSyncStore } from "./sync";
import { useToastStore } from "./toast";

function status(overrides: Partial<SyncStatus> = {}): SyncStatus {
  return {
    account_id: 1,
    phase: "waiting",
    last_synced_at: 1_000,
    next_sync_at: 1_060,
    progress: null,
    problem: null,
    unreadable: [],
    budget: null,
    ...overrides,
  };
}

let emitSync: (payload: readonly SyncStatus[]) => void = () => undefined;

describe("sync store", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
    emitSync = () => undefined;
    backendMock.on.mockImplementation((_name, handler) => {
      emitSync = handler;
      return () => undefined;
    });
    backendMock.getSyncStatus.mockResolvedValue([status()]);
    backendMock.syncNow.mockResolvedValue(undefined);
  });

  it("loads statuses and listens for changes", async () => {
    const store = useSyncStore();
    store.start();
    await Promise.resolve();
    await Promise.resolve();
    expect(backendMock.on).toHaveBeenCalledWith("sync-changed", expect.any(Function));
    expect(store.statuses).toHaveLength(1);
    expect(store.loaded).toBe(true);

    emitSync([status({ account_id: 2, progress: { done: 1, total: 3 } })]);
    expect(store.statuses[0]?.account_id).toBe(2);
  });

  it("picks the most important problem across accounts", async () => {
    const store = useSyncStore();
    await store.load();
    store.statuses = [
      status({ account_id: 1, problem: "unexpected" }),
      status({ account_id: 2, problem: "offline" }),
      status({
        account_id: 3,
        problem: "rate_limited",
        budget: { limit: 5000, remaining: 10, resets_at: 2000 },
      }),
      status({
        account_id: 4,
        problem: "rate_limited",
        budget: { limit: 5000, remaining: 10, resets_at: 3000 },
      }),
    ];
    expect(store.mainProblem?.problem).toBe("offline");
    expect(store.mainProblem?.accountIds).toEqual([2]);

    store.statuses = [
      status({ account_id: 1, problem: "offline" }),
      status({ account_id: 2, problem: "signed_out" }),
    ];
    expect(store.mainProblem?.problem).toBe("signed_out");
    expect(store.mainProblem?.accountIds).toEqual([2]);

    store.statuses = [
      status({
        account_id: 3,
        problem: "rate_limited",
        budget: { limit: 5000, remaining: 10, resets_at: 2000 },
      }),
      status({
        account_id: 4,
        problem: "rate_limited",
        budget: { limit: 5000, remaining: 10, resets_at: 3000 },
      }),
    ];
    expect(store.mainProblem).toMatchObject({
      problem: "rate_limited",
      accountIds: [3, 4],
      resetsAt: 3000,
    });
  });

  it("collects unreadable pull requests and calls syncNow", async () => {
    const store = useSyncStore();
    const toast = useToastStore();
    backendMock.getSyncStatus.mockResolvedValue([
      status({ account_id: 1, unreadable: ["acme/web#12"] }),
      status({ account_id: 2, unreadable: ["acme/api#7"] }),
    ]);
    await store.load();
    expect(store.unreadable).toEqual(["acme/web#12", "acme/api#7"]);

    await store.syncNow();
    expect(backendMock.syncNow).toHaveBeenCalledOnce();

    backendMock.syncNow.mockRejectedValueOnce(new Error("offline"));
    await store.syncNow();
    expect(toast.toasts).toHaveLength(1);
    expect(toast.toasts[0]?.message).toBe("Couldn't sync right now.");
    expect(toast.toasts[0]?.variant).toBe("danger");
  });
});
