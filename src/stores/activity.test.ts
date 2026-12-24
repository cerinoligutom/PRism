import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { ActivityItem, PullRequestKey } from "@/api/types";
import { makeTestAsk } from "@/lib/testFixtures";
import { useActivityStore } from "./activity";
import { useAccountsStore } from "./accounts";
import { useToastStore } from "./toast";

const backendMock = vi.hoisted(() => ({
  getActivity: vi.fn<() => Promise<ActivityItem[]>>(),
  markSeen: vi.fn<(key: PullRequestKey, asks: readonly string[]) => Promise<void>>(),
  markAllSeen: vi.fn<(accountId: number | null) => Promise<void>>(),
  on: vi.fn<
    (name: string, handler: (payload: { revision: number }) => void) => () => void
  >(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  let reject: (reason: unknown) => void = () => undefined;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

function item(
  at: number,
  state: ActivityItem["state"],
  key = "ask-1",
  accountId = 1,
): ActivityItem {
  return {
    pull_request: { account_id: accountId, id: `PR_${key}` },
    owner: "acme",
    repo: "web",
    number: 12,
    title: "Fix it",
    base_branch: "main",
    ask: makeTestAsk({ key, at }),
    state,
  };
}

let emitInbox: (payload: { revision: number }) => void = () => undefined;

describe("activity store", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
    window.localStorage.clear();
    emitInbox = () => undefined;
    backendMock.getActivity.mockResolvedValue([
      item(10, "new", "a"),
      item(20, "seen", "b"),
    ]);
    backendMock.markSeen.mockResolvedValue(undefined);
    backendMock.markAllSeen.mockResolvedValue(undefined);
    backendMock.on.mockImplementation((_name, handler) => {
      emitInbox = handler;
      return () => undefined;
    });
  });

  it("loads newest first and refreshes on inbox changes without two requests", async () => {
    const store = useActivityStore();
    const first = deferred<ActivityItem[]>();
    const second = deferred<ActivityItem[]>();
    backendMock.getActivity
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    store.start();
    await Promise.resolve();
    expect(backendMock.getActivity).toHaveBeenCalledTimes(1);
    emitInbox({ revision: 2 });
    emitInbox({ revision: 3 });
    expect(backendMock.getActivity).toHaveBeenCalledTimes(1);
    first.resolve([item(10, "new", "a"), item(20, "seen", "b")]);
    await settle();
    expect(backendMock.getActivity).toHaveBeenCalledTimes(2);
    expect(store.items[0]?.ask.at).toBe(20);
    expect(store.loaded).toBe(true);
    second.resolve([item(30, "new", "b")]);
    await settle();
    expect(store.items.map((entry) => entry.ask.key)).toEqual(["b"]);
  });

  it("remembers the filter on this computer", () => {
    const store = useActivityStore();
    expect(store.filter).toBe("all");
    store.setFilter("needs_you");
    expect(window.localStorage.getItem("prism:activity:filter")).toBe("needs_you");
    setActivePinia(createPinia());
    expect(useActivityStore().filter).toBe("needs_you");
  });

  it("marks one line seen at once and rolls back on failure", async () => {
    const store = useActivityStore();
    const toast = useToastStore();
    await store.refresh();
    const first = store.items.find((entry) => entry.state === "new");
    if (first === undefined) throw new Error("missing item");
    backendMock.markSeen.mockRejectedValueOnce(new Error("no"));
    expect(await store.markSeen(first)).toBe(false);
    expect(store.items.find((entry) => entry.ask.key === "a")?.state).toBe("new");
    expect(toast.toasts[0]?.message).toBe("Couldn't mark it as seen.");
    expect(toast.toasts[0]?.variant).toBe("danger");

    const fresh = store.items.find((entry) => entry.state === "new");
    if (fresh === undefined) throw new Error("missing item");
    expect(await store.markSeen(fresh)).toBe(true);
    expect(store.items.find((entry) => entry.ask.key === "a")?.state).toBe("seen");
    expect(backendMock.markSeen).toHaveBeenCalledWith(first.pull_request, ["a"]);
  });

  it("marks all as seen only when something is new", async () => {
    const store = useActivityStore();
    await store.refresh();
    expect(store.newCount).toBe(1);
    await store.markAllSeen();
    expect(store.newCount).toBe(0);
    expect(backendMock.markAllSeen).toHaveBeenCalledOnce();
    expect(backendMock.markAllSeen).toHaveBeenCalledWith(null);
    await store.markAllSeen();
    expect(backendMock.markAllSeen).toHaveBeenCalledOnce();
  });

  it("marks all as seen for the selected account only", async () => {
    const accounts = useAccountsStore();
    accounts.selectedId = 2;
    backendMock.getActivity.mockResolvedValue([
      item(10, "new", "a", 1),
      item(20, "new", "b", 2),
    ]);
    const store = useActivityStore();
    await store.refresh();

    expect(await store.markAllSeen()).toBe(true);

    expect(backendMock.markAllSeen).toHaveBeenCalledWith(2);
    expect(store.items.find((entry) => entry.ask.key === "a")?.state).toBe("new");
    expect(store.items.find((entry) => entry.ask.key === "b")?.state).toBe("seen");
  });
});
