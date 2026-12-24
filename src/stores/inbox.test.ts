import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Ask, Inbox, PullRequestKey, Row } from "@/api/types";
import { makeTestAsk, makeTestPerson, makeTestRow } from "@/lib/testFixtures";

const backendMock = vi.hoisted(() => ({
  getInbox: vi.fn<() => Promise<Inbox>>(),
  markSeen: vi.fn<(key: PullRequestKey, asks: readonly string[]) => Promise<void>>(),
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

  it("tracks announced revisions until the inbox catches up", async () => {
    const store = useInboxStore();
    backendMock.getInbox.mockResolvedValueOnce(inbox({ revision: 5, rows: [], new_count: 0 }));
    store.start();
    await settle();
    expect(store.current).toBe(true);

    const next = deferred<Inbox>();
    backendMock.getInbox.mockReturnValueOnce(next.promise);
    emitInbox({ revision: 6 });
    expect(store.announcedRevision).toBe(6);
    expect(store.current).toBe(false);
    emitInbox({ revision: 4 });
    expect(store.announcedRevision).toBe(6);

    next.resolve(inbox({ revision: 6, rows: [replyRow()], new_count: 1 }));
    await settle();
    expect(store.current).toBe(true);
    expect(store.rows[0]?.key.id).toBe("PR_1");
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

  it("makes one more request when an event arrives while a request fails", async () => {
    const first = deferred<Inbox>();
    backendMock.getInbox
      .mockReturnValueOnce(first.promise)
      .mockResolvedValueOnce(inbox({ revision: 2 }));
    const store = useInboxStore();
    store.start();
    await Promise.resolve();
    emitInbox({ revision: 2 });
    first.reject(new Error("boom"));
    await settle();
    expect(backendMock.getInbox).toHaveBeenCalledTimes(2);
    expect(store.inbox.revision).toBe(2);
  });

  it("calls the backend for markSeen and shows a toast when it fails", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    await store.refresh();
    expect(await store.markSeen(KEY, ["ask-1"])).toBe(true);
    expect(backendMock.markSeen).toHaveBeenCalledWith(KEY, ["ask-1"]);
    expect(toast.toasts).toHaveLength(0);

    backendMock.markSeen.mockRejectedValueOnce(new Error("nope"));
    expect(await store.markSeen(KEY, ["ask-1"])).toBe(false);
    expect(toast.toasts).toHaveLength(1);
    expect(toast.toasts[0]?.message).toBe("Couldn't mark it as seen.");
    expect(toast.toasts[0]?.variant).toBe("danger");
  });

  it("marks a conversation done with an Undo toast", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    expect(await store.markDone(KEY, ["ask-1"])).toBe(true);
    expect(backendMock.markDone).toHaveBeenCalledWith(KEY, ["ask-1"]);
    expect(toast.toasts[0]?.action?.label).toBe("Undo");
    expect(toast.toasts[0]?.variant).toBe("success");

    toast.toasts[0]?.action?.run();
    await settle();
    expect(backendMock.undoDone).toHaveBeenCalledWith(KEY, ["ask-1"]);
  });

  it("names the pull request in the done and archive toasts", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    backendMock.getInbox.mockResolvedValue(
      inbox({ rows: [replyRow(), replyRow({ key: KEY_2, number: 2 })] }),
    );
    await store.refresh();
    expect(await store.markDone(KEY, ["ask-1"])).toBe(true);
    expect(toast.toasts.at(-1)?.message).toBe("Marked as done in acme/web #1");
    expect(toast.toasts.at(-1)?.variant).toBe("success");
    expect(await store.archive([KEY])).toBe(true);
    expect(toast.toasts.at(-1)?.message).toBe("Archived acme/web #1");
    expect(toast.toasts.at(-1)?.variant).toBe("success");
    expect(await store.archive([KEY, KEY_2])).toBe(true);
    expect(toast.toasts.at(-1)?.message).toBe("Archived 2 pull requests");
  });

  it("shows a danger toast when markDone, undoDone or archive fails", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    backendMock.markDone.mockRejectedValueOnce(new Error("nope"));
    expect(await store.markDone(KEY, ["ask-1"])).toBe(false);
    expect(toast.toasts.at(-1)?.action).toBeUndefined();
    expect(toast.toasts.at(-1)?.message).toBe("Couldn't mark it as done.");
    expect(toast.toasts.at(-1)?.variant).toBe("danger");

    backendMock.undoDone.mockRejectedValueOnce(new Error("nope"));
    expect(await store.undoDone(KEY, ["ask-1"])).toBe(false);
    expect(toast.toasts.at(-1)?.message).toBe("Couldn't undo.");
    expect(toast.toasts.at(-1)?.variant).toBe("danger");

    backendMock.archive.mockRejectedValueOnce(new Error("nope"));
    expect(await store.archive([KEY])).toBe(false);
    expect(toast.toasts.at(-1)?.message).toBe("Couldn't archive.");
    expect(toast.toasts.at(-1)?.variant).toBe("danger");
  });

  it("archives with an Undo toast and unarchives when it fails", async () => {
    const store = useInboxStore();
    const toast = useToastStore();
    expect(await store.archive([KEY])).toBe(true);
    expect(backendMock.archive).toHaveBeenCalledWith([KEY]);
    expect(toast.toasts[0]?.action?.label).toBe("Undo");

    toast.toasts[0]?.action?.run();
    await settle();
    expect(backendMock.unarchive).toHaveBeenCalledWith([KEY]);

    backendMock.unarchive.mockRejectedValueOnce(new Error("nope"));
    expect(await store.unarchive([KEY])).toBe(false);
    expect(toast.toasts.at(-1)?.message).toBe("Couldn't undo.");
    expect(toast.toasts.at(-1)?.variant).toBe("danger");
  });

  it("does nothing for empty key or ask lists", async () => {
    const store = useInboxStore();
    expect(await store.markSeen(KEY, [])).toBe(true);
    expect(await store.markDone(KEY, [])).toBe(true);
    expect(await store.undoDone(KEY, [])).toBe(true);
    expect(await store.archive([])).toBe(true);
    expect(await store.unarchive([])).toBe(true);
    expect(backendMock.markSeen).not.toHaveBeenCalled();
    expect(backendMock.archive).not.toHaveBeenCalled();
  });
});
