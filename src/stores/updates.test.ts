import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Update } from "@/api/types";
import {
  UPDATE_CHECK_FAILED_MESSAGE,
  UPDATE_INSTALL_FAILED_MESSAGE,
  useUpdatesStore,
} from "./updates";

const backendMock = vi.hoisted(() => ({
  checkForUpdate: vi.fn<() => Promise<Update | null>>(),
  installUpdate: vi.fn<() => Promise<void>>(),
  on: vi.fn<
    (name: string, handler: (payload: Update) => void) => () => void
  >(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

const UPDATE: Update = { version: "2.1.0", notes: "Faster sync." };

function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  let reject: (reason: unknown) => void = () => undefined;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

let emitUpdate: (update: Update) => void = () => undefined;

describe("updates store", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
    emitUpdate = () => undefined;
    backendMock.on.mockImplementation((_name, handler) => {
      emitUpdate = handler;
      return () => undefined;
    });
    backendMock.checkForUpdate.mockResolvedValue(null);
    backendMock.installUpdate.mockResolvedValue(undefined);
  });

  it("starts with nothing and listens for update-available", () => {
    const store = useUpdatesStore();
    expect(store.state.kind).toBe("nothing");
    store.start();
    expect(backendMock.on).toHaveBeenCalledWith("update-available", expect.any(Function));
    emitUpdate(UPDATE);
    expect(store.state.kind).toBe("available");
    expect(store.availableVersion).toBe("2.1.0");
    expect(store.currentUpdate).toEqual(UPDATE);
  });

  it("checks and records up to date, available and a failed check", async () => {
    const store = useUpdatesStore();
    const pending = deferred<Update | null>();
    backendMock.checkForUpdate.mockReturnValueOnce(pending.promise);
    const checking = store.check();
    expect(store.state.kind).toBe("checking");
    pending.resolve(null);
    await checking;
    expect(store.state.kind).toBe("up_to_date");
    if (store.state.kind === "up_to_date") {
      expect(store.state.since).toBeGreaterThan(0);
    }

    backendMock.checkForUpdate.mockResolvedValueOnce(UPDATE);
    await store.check();
    expect(store.state).toMatchObject({ kind: "available", update: UPDATE });

    backendMock.checkForUpdate.mockRejectedValueOnce(new Error("offline"));
    await store.check();
    expect(store.state).toEqual({
      kind: "check_failed",
      message: UPDATE_CHECK_FAILED_MESSAGE,
    });
  });

  it("installs once at a time and reports a failed install", async () => {
    const store = useUpdatesStore();
    store.start();
    emitUpdate(UPDATE);
    const pending = deferred<void>();
    backendMock.installUpdate.mockReturnValueOnce(pending.promise);
    const first = store.install();
    expect(store.state.kind).toBe("installing");
    expect(store.installing).toBe(true);
    await store.install();
    expect(backendMock.installUpdate).toHaveBeenCalledTimes(1);
    pending.resolve();
    await first;
    expect(store.state.kind).toBe("installing");

    store.state = { kind: "available", update: UPDATE, since: 1 };
    backendMock.installUpdate.mockRejectedValueOnce(new Error("no disk"));
    await store.install();
    expect(store.state).toEqual({
      kind: "install_failed",
      update: UPDATE,
      since: 1,
      message: UPDATE_INSTALL_FAILED_MESSAGE,
    });
    expect(store.availableVersion).toBe("2.1.0");
  });

  it("ignores an install when no update is known", async () => {
    const store = useUpdatesStore();
    await store.install();
    expect(backendMock.installUpdate).not.toHaveBeenCalled();
  });
});
