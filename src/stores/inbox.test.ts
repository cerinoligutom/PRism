import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Ask, Inbox, PullRequestKey, Row } from "@/api/types";
import { makeTestAsk, makeTestPerson, makeTestRow } from "@/lib/testFixtures";

const backendMock = vi.hoisted(() => ({
  getInbox: vi.fn<() => Promise<Inbox>>(),
  markSeen: vi.fn<(key: PullRequestKey, asks: readonly string[]) => Promise<void>>(),
  markAllSeen: vi.fn<() => Promise<void>>(),
  markDone: vi.fn<(key: PullRequestKey, asks: readonly string[]) => Promise<void>>(),
  undoDone: vi.fn<(key: PullRequestKey, asks: readonly string[]) => Promise<void>>(),
  archive: vi.fn<(keys: readonly PullRequestKey[]) => Promise<void>>(),
  unarchive: vi.fn<(keys: readonly PullRequestKey[]) => Promise<void>>(),
  on: vi.fn<
    (name: string, handler: (payload: { revision: number }) => void) => () => void
  >(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useInboxStore } from "./inbox";
import { useToastStore } from "./toast";

const KEY: PullRequestKey = { account_id: 1, id: "PR_1" };
const KEY_2: PullRequestKey = { account_id: 1, id: "PR_2" };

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

function sampleAsk(overrides: Partial<Ask> = {}): Ask {
  return makeTestAsk({
    key: "ask-1",
    kind: "reply",
    is_new: true,
    thread: "t1",
    comment: "c1",
    excerpt: "Can you check this?",
    ...overrides,
  });
}

function replyRow(overrides: Partial<Row> = {}): Row {
  return makeTestRow({
    key: KEY,
    section: "needs_reply",
    is_yours: true,
    author: makeTestPerson("you"),
    asks: [sampleAsk()],
    is_new: true,
    ...overrides,
  });
}

function inbox(overrides: Partial<Inbox> = {}): Inbox {
  return { revision: 5, rows: [replyRow()], new_count: 1, ...overrides };
}

let emitInbox: (payload: { revision: number }) => void = () => undefined;

describe("inbox store", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
    emitInbox = () => undefined;
    backendMock.getInbox.mockResolvedValue(inbox());
    backendMock.markSeen.mockResolvedValue(undefined);
    backendMock.markAllSeen.mockResolvedValue(undefined);
    backendMock.markDone.mockResolvedValue(undefined);
    backendMock.undoDone.mockResolvedValue(undefined);
    backendMock.archive.mockResolvedValue(undefined);
    backendMock.unarchive.mockResolvedValue(undefined);
    backendMock.on.mockImplementation((_name, handler) => {
      emitInbox = handler;
      return () => undefined;
    });
  });

  it("loads at the start, refreshes on events and ignores lower revisions", async () => {
    const store = useInboxStore();
    const first = inbox({ revision: 5 });
    const second = inbox({
      revision: 6,
      rows: [replyRow({ key: KEY_2, title: "Newer pull request" })],
      new_count: 0,
    });
    backendMock.getInbox
      .mockResolvedValueOnce(first)
      .mockResolvedValueOnce(second)
      .mockResolvedValueOnce(inbox({ revision: 4, rows: [], new_count: 9 }));
    store.start();
    await settle();
    expect(backendMock.on).toHaveBeenCalledWith("inbox-changed", expect.any(Function));
    expect(store.rows[0]?.key.id).toBe("PR_1");
    expect(store.loaded).toBe(true);

    emitInbox({ revision: 6 });
    await settle();
    expect(store.rows[0]?.title).toBe("Newer pull request");
    expect(store.inbox.revision).toBe(6);

    await store.refresh();
    expect(store.inbox.revision).toBe(6);
    expect(store.rows[0]?.title).toBe("Newer pull request");
  });

  it("never sends two requests at once and follows events with exactly one more", async () => {
    const first = deferred<Inbox>();
    const second = deferred<Inbox>();
    backendMock.getInbox
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    const store = useInboxStore();
    store.start();
    await Promise.resolve();
    expect(backendMock.getInbox).toHaveBeenCalledTimes(1);

    emitInbox({ revision: 2 });
    emitInbox({ revision: 3 });
    emitInbox({ revision: 4 });
    expect(backendMock.getInbox).toHaveBeenCalledTimes(1);

    first.resolve(inbox({ revision: 2 }));
    await settle();
    expect(backendMock.getInbox).toHaveBeenCalledTimes(2);

    second.resolve(inbox({ revision: 4 }));
    await settle();
    expect(backendMock.getInbox).toHaveBeenCalledTimes(2);
    expect(store.inbox.revision).toBe(4);
  });

  it("marks a row as seen at once and puts it back when the call fails", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    await store.refresh();

    const pending = deferred<void>();
    backendMock.markSeen.mockReturnValueOnce(pending.promise);
    const saving = store.markSeen(KEY, ["ask-1"]);
    expect(store.rows[0]?.asks[0]?.is_new).toBe(false);
    expect(store.rows[0]?.is_new).toBe(false);
    expect(store.newCount).toBe(0);
    pending.resolve();
    expect(await saving).toBe(true);
    expect(toast.toasts).toHaveLength(0);

    backendMock.markSeen.mockRejectedValueOnce(new Error("nope"));
    const failing = await store.markSeen(KEY, ["ask-1"]);
    expect(failing).toBe(false);
    expect(toast.toasts).toHaveLength(1);
    expect(toast.toasts[0]?.variant).toBe("danger");
  });

  it("rolls back a failed markSeen", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    await store.refresh();
    backendMock.markSeen.mockRejectedValueOnce(new Error("nope"));
    const result = await store.markSeen(KEY, ["ask-1"]);
    expect(result).toBe(false);
    expect(store.rows[0]?.asks[0]?.is_new).toBe(true);
    expect(store.rows[0]?.is_new).toBe(true);
    expect(store.newCount).toBe(1);
    expect(toast.toasts[0]?.variant).toBe("danger");
  });

  it("marks everything as seen and rolls back on failure", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    await store.refresh();
    expect(await store.markAllSeen()).toBe(true);
    expect(store.rows.every((row) => !row.is_new)).toBe(true);
    expect(store.newCount).toBe(0);

    backendMock.getInbox.mockResolvedValueOnce(inbox());
    await store.refresh();
    backendMock.markAllSeen.mockRejectedValueOnce(new Error("nope"));
    expect(await store.markAllSeen()).toBe(false);
    expect(store.rows[0]?.is_new).toBe(true);
    expect(store.newCount).toBe(1);
    expect(toast.toasts).toHaveLength(1);
  });

  it("marks a conversation done with an Undo toast that restores it", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    await store.refresh();

    const result = await store.markDone(KEY, ["ask-1"]);
    expect(result).toBe(true);
    expect(store.rows[0]?.asks).toEqual([]);
    expect(store.rows[0]?.section).toBe("waiting");
    expect(store.rows[0]?.is_new).toBe(false);
    expect(backendMock.markDone).toHaveBeenCalledWith(KEY, ["ask-1"]);
    expect(toast.toasts[0]?.action?.label).toBe("Undo");

    toast.toasts[0]?.action?.run();
    await settle();
    expect(backendMock.undoDone).toHaveBeenCalledWith(KEY, ["ask-1"]);
    expect(store.rows[0]?.asks).toHaveLength(1);
    expect(store.rows[0]?.asks[0]?.is_new).toBe(true);
    expect(store.rows[0]?.section).toBe("needs_reply");
  });

  it("rolls back a failed markDone", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    await store.refresh();
    backendMock.markDone.mockRejectedValueOnce(new Error("nope"));
    expect(await store.markDone(KEY, ["ask-1"])).toBe(false);
    expect(store.rows[0]?.asks).toHaveLength(1);
    expect(store.rows[0]?.section).toBe("needs_reply");
    expect(store.rows[0]?.is_new).toBe(true);
    expect(toast.toasts[0]?.variant).toBe("danger");
  });

  it("rolls back a failed undoDone", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    await store.refresh();
    await store.markDone(KEY, ["ask-1"]);
    backendMock.undoDone.mockRejectedValueOnce(new Error("nope"));
    expect(await store.undoDone(KEY, ["ask-1"])).toBe(false);
    expect(store.rows[0]?.asks).toEqual([]);
    expect(store.rows[0]?.section).toBe("waiting");
    expect(toast.toasts.some((item) => item.variant === "danger")).toBe(true);
  });

  it("archives at once with an Undo toast that puts the row back", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    backendMock.getInbox.mockResolvedValueOnce(
      inbox({
        rows: [
          replyRow(),
          replyRow({ key: KEY_2, title: "Second", asks: [] , is_new: false }),
        ],
        new_count: 1,
      }),
    );
    await store.refresh();

    expect(await store.archive([KEY])).toBe(true);
    expect(store.rows.map((row) => row.key.id)).toEqual(["PR_2"]);
    expect(store.newCount).toBe(0);
    expect(backendMock.archive).toHaveBeenCalledWith([KEY]);
    expect(toast.toasts[0]?.action?.label).toBe("Undo");

    toast.toasts[0]?.action?.run();
    await settle();
    expect(backendMock.unarchive).toHaveBeenCalledWith([KEY]);
    expect(store.rows.map((row) => row.key.id)).toEqual(["PR_1", "PR_2"]);
  });

  it("rolls back a failed archive and a failed unarchive", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    await store.refresh();
    backendMock.archive.mockRejectedValueOnce(new Error("nope"));
    expect(await store.archive([KEY])).toBe(false);
    expect(store.rows.map((row) => row.key.id)).toEqual(["PR_1"]);
    expect(toast.toasts[0]?.variant).toBe("danger");

    backendMock.unarchive.mockRejectedValueOnce(new Error("nope"));
    expect(await store.unarchive([KEY])).toBe(false);
    expect(toast.toasts.at(-1)?.variant).toBe("danger");
  });
});
