import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { PullRequestKey, Row } from "@/api/types";
import { makeTestRow } from "@/lib/testFixtures";

const backendMock = vi.hoisted(() => ({
  getArchive: vi.fn<() => Promise<Row[]>>(),
  unarchive: vi.fn<(keys: readonly PullRequestKey[]) => Promise<void>>(),
  archive: vi.fn<(keys: readonly PullRequestKey[]) => Promise<void>>(),
  on: vi.fn(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import { useArchiveStore } from "@/stores/archive";
import { useToastStore } from "@/stores/toast";

const KEY_1: PullRequestKey = { account_id: 1, id: "one" };

function row(id: string, archivedAt: number): Row {
  return makeTestRow({
    key: { account_id: 1, id },
    state: "merged",
    status: "merged",
    archived_at: archivedAt,
  });
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (error: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

async function settle(): Promise<void> {
  await Promise.resolve();
  await Promise.resolve();
  await new Promise((resolve) => setTimeout(resolve, 0));
}

describe("archive store", () => {
  let listener: (() => void) | null = null;

  beforeEach(() => {
    vi.clearAllMocks();
    listener = null;
    setActivePinia(createPinia());
    backendMock.on.mockImplementation((_event: string, callback: () => void) => {
      listener = callback;
      return () => {
        listener = null;
      };
    });
    backendMock.getArchive.mockResolvedValue([]);
    backendMock.unarchive.mockResolvedValue(undefined);
    backendMock.archive.mockResolvedValue(undefined);
  });

  it("loads the archive when it starts and refreshes on inbox-changed", async () => {
    const store = useArchiveStore();
    backendMock.getArchive.mockResolvedValue([row("one", 20), row("two", 10)]);
    store.start();
    await settle();
    expect(store.loaded).toBe(true);
    expect(store.rows.map((item) => item.key.id)).toEqual(["one", "two"]);
    expect(store.sortedRows.map((item) => item.key.id)).toEqual(["one", "two"]);

    backendMock.getArchive.mockResolvedValue([row("one", 20)]);
    listener?.();
    await settle();
    expect(store.rows).toHaveLength(1);
  });

  it("never has two requests in flight and folds events into one more request", async () => {
    const store = useArchiveStore();
    const first = deferred<Row[]>();
    const second = deferred<Row[]>();
    backendMock.getArchive
      .mockReturnValueOnce(first.promise)
      .mockReturnValueOnce(second.promise);
    store.start();
    expect(backendMock.getArchive).toHaveBeenCalledTimes(1);
    listener?.();
    listener?.();
    listener?.();
    expect(backendMock.getArchive).toHaveBeenCalledTimes(1);
    first.resolve([row("one", 20)]);
    await settle();
    expect(backendMock.getArchive).toHaveBeenCalledTimes(2);
    second.resolve([row("one", 20), row("two", 10)]);
    await settle();
    expect(store.rows).toHaveLength(2);
    expect(backendMock.getArchive).toHaveBeenCalledTimes(2);
  });

  it("stops listening and reloads when started again", async () => {
    const store = useArchiveStore();
    store.start();
    await settle();
    store.stop();
    expect(listener).toBeNull();
    backendMock.getArchive.mockClear();
    store.start();
    await settle();
    expect(backendMock.getArchive).toHaveBeenCalledTimes(1);
  });

  it("sorts the most recently archived first", () => {
    const store = useArchiveStore();
    store.rows = [row("old", 10), row("new", 30), row("middle", 20)];
    expect(store.sortedRows.map((item) => item.key.id)).toEqual(["new", "middle", "old"]);
  });

  it("takes a row out straight away and can undo it", async () => {
    const store = useArchiveStore();
    const toast = useToastStore();
    store.rows = [row("one", 20), row("two", 10)];
    const result = store.takeOut([KEY_1]);
    expect(store.rows.map((item) => item.key.id)).toEqual(["two"]);
    await expect(result).resolves.toBe(true);
    expect(backendMock.unarchive).toHaveBeenCalledWith([KEY_1]);
    const shown = toast.toasts[0];
    expect(shown?.message).toBe("Took acme/web #1 out of the archive");
    expect(shown?.action?.label).toBe("Undo");
    expect(shown?.variant).toBe("success");

    shown?.action?.run();
    await settle();
    expect(backendMock.archive).toHaveBeenCalledWith([KEY_1]);
    expect(store.rows.map((item) => item.key.id)).toEqual(["one", "two"]);
  });

  it("counts several pull requests", async () => {
    const store = useArchiveStore();
    const toast = useToastStore();
    store.rows = [row("one", 20), row("two", 10)];
    await store.takeOut([
      { account_id: 1, id: "one" },
      { account_id: 1, id: "two" },
    ]);
    expect(toast.toasts.at(-1)?.message).toBe("Took 2 pull requests out of the archive");
  });

  it("puts the row back when taking it out fails", async () => {
    const store = useArchiveStore();
    const toast = useToastStore();
    backendMock.unarchive.mockRejectedValue(new Error("no"));
    store.rows = [row("one", 20), row("two", 10)];
    await expect(store.takeOut([KEY_1])).resolves.toBe(false);
    expect(store.rows.map((item) => item.key.id)).toEqual(["one", "two"]);
    expect(toast.toasts[0]?.message).toBe("Couldn't take it out of the archive.");
    expect(toast.toasts[0]?.variant).toBe("danger");
  });

  it("restores the archive when undo fails", async () => {
    const store = useArchiveStore();
    const toast = useToastStore();
    backendMock.archive.mockRejectedValue(new Error("no"));
    store.rows = [row("one", 20), row("two", 10)];
    await store.takeOut([KEY_1]);
    await store.putBack([KEY_1]);
    expect(store.rows.map((item) => item.key.id)).toEqual(["two"]);
    expect(toast.toasts.at(-1)?.message).toBe("Couldn't undo.");
    expect(toast.toasts.some((item) => item.variant === "danger")).toBe(true);
  });
});
