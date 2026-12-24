import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { useToastStore } from "./toast";

describe("toast store", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("shows a toast with defaults and an optional action", () => {
    const store = useToastStore();
    const action = { label: "Undo", run: vi.fn() };
    const id = store.show("Archived", { action, variant: "success", duration: 0 });
    expect(store.toasts).toHaveLength(1);
    expect(store.toasts[0]).toMatchObject({
      id,
      message: "Archived",
      variant: "success",
      duration: 0,
      action,
    });
  });

  it("has no timers of its own", () => {
    const store = useToastStore();
    store.show("Done");
    expect(vi.getTimerCount()).toBe(0);
  });

  it("auto-dismisses after its duration", () => {
    const store = useToastStore();
    store.show("Done", { duration: 1000 });
    store.countDown(999);
    expect(store.toasts).toHaveLength(1);
    store.countDown(1);
    expect(store.toasts).toHaveLength(0);
  });

  it("takes the elapsed time off every toast and keeps a sticky one", () => {
    const store = useToastStore();
    const plain = store.show("One");
    const short = store.show("Two", { duration: 1000 });
    const sticky = store.show("Sticky", { duration: 0 });
    store.countDown(500);
    expect(store.toasts.map((toast) => toast.id)).toEqual([plain, short, sticky]);
    store.countDown(500);
    expect(store.toasts.map((toast) => toast.id)).toEqual([plain, sticky]);
    store.countDown(2999);
    expect(store.toasts.map((toast) => toast.id)).toEqual([plain, sticky]);
    store.countDown(1);
    expect(store.toasts.map((toast) => toast.id)).toEqual([sticky]);
    store.countDown(60_000);
    expect(store.toasts.map((toast) => toast.id)).toEqual([sticky]);
  });

  it("dismisses and clears", () => {
    const store = useToastStore();
    const first = store.show("One", { duration: 0 });
    store.show("Two", { duration: 0 });
    store.dismiss(first);
    expect(store.toasts.map((toast) => toast.message)).toEqual(["Two"]);
    store.clear();
    expect(store.toasts).toEqual([]);
    store.countDown(1000);
    expect(store.toasts).toEqual([]);
  });

  it("stays eight seconds with an action and four without", () => {
    const store = useToastStore();
    const plain = store.show("Plain");
    const action = store.show("With action", { action: { label: "Undo", run: vi.fn() } });
    expect(store.toasts.find((toast) => toast.id === plain)?.duration).toBe(4000);
    expect(store.toasts.find((toast) => toast.id === action)?.duration).toBe(8000);
    store.countDown(3999);
    expect(store.toasts).toHaveLength(2);
    store.countDown(1);
    expect(store.toasts.map((toast) => toast.id)).toEqual([action]);
    store.countDown(3999);
    expect(store.toasts).toHaveLength(1);
    store.countDown(1);
    expect(store.toasts).toHaveLength(0);
  });

  it("runs the action on the newest toast with one and dismisses it", () => {
    const store = useToastStore();
    const older = vi.fn();
    const newer = vi.fn();
    store.show("No action");
    store.show("Older action", { action: { label: "Undo", run: older } });
    store.show("Newer action", { action: { label: "Undo", run: newer } });
    store.show("Nothing to undo");
    expect(store.runLatestAction()).toBe(true);
    expect(newer).toHaveBeenCalledOnce();
    expect(older).not.toHaveBeenCalled();
    expect(store.toasts.some((toast) => toast.message === "Newer action")).toBe(false);
    expect(store.toasts.some((toast) => toast.message === "Older action")).toBe(true);
    expect(store.runLatestAction()).toBe(true);
    expect(older).toHaveBeenCalledOnce();
    expect(store.runLatestAction()).toBe(false);
  });

  it("keeps at most four visible and drops the oldest with its time", () => {
    const store = useToastStore();
    const first = store.show("Toast 0", { duration: 1000 });
    store.show("Toast 1", { duration: 0 });
    store.show("Toast 2", { duration: 0 });
    store.show("Toast 3", { duration: 0 });
    store.show("Toast 4", { duration: 0 });
    expect(store.toasts).toHaveLength(4);
    expect(store.toasts.map((toast) => toast.id)).not.toContain(first);
    expect(store.toasts[0]?.message).toBe("Toast 1");
    expect(store.toasts[3]?.message).toBe("Toast 4");
    store.countDown(1000);
    expect(store.toasts).toHaveLength(4);
  });

  it("replaces an earlier toast with the same message", () => {
    const store = useToastStore();
    store.show("Other", { duration: 0 });
    const first = store.show("Couldn't open the link.", { variant: "danger" });
    const second = store.show("Couldn't open the link.", { variant: "danger" });
    expect(store.toasts.map((toast) => toast.message)).toEqual([
      "Other",
      "Couldn't open the link.",
    ]);
    expect(store.toasts.map((toast) => toast.id)).not.toContain(first);
    expect(store.toasts.at(-1)?.id).toBe(second);
  });

  it("keeps both when each has its own way back", () => {
    const store = useToastStore();
    const firstRun = vi.fn();
    const message = "Marked as done in acme/web #482";
    const first = store.show(message, { action: { label: "Undo", run: firstRun } });
    store.show(message, { action: { label: "Undo", run: vi.fn() } });
    expect(store.toasts).toHaveLength(2);
    store.runAction(first);
    expect(firstRun).toHaveBeenCalledOnce();
  });
});
