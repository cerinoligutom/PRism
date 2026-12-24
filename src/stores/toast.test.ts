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

  it("auto-dismisses after its duration", () => {
    const store = useToastStore();
    store.show("Done", { duration: 1000 });
    expect(store.toasts).toHaveLength(1);
    vi.advanceTimersByTime(1000);
    expect(store.toasts).toHaveLength(0);
  });

  it("dismisses and clears", () => {
    const store = useToastStore();
    const first = store.show("One", { duration: 0 });
    store.show("Two", { duration: 0 });
    store.dismiss(first);
    expect(store.toasts.map((toast) => toast.message)).toEqual(["Two"]);
    store.clear();
    expect(store.toasts).toEqual([]);
  });

  it("stays eight seconds with an action and four without", () => {
    const store = useToastStore();
    const plain = store.show("Plain");
    const action = store.show("With action", { action: { label: "Undo", run: vi.fn() } });
    expect(store.toasts.find((toast) => toast.id === plain)?.duration).toBe(4000);
    expect(store.toasts.find((toast) => toast.id === action)?.duration).toBe(8000);
    vi.advanceTimersByTime(3999);
    expect(store.toasts).toHaveLength(2);
    vi.advanceTimersByTime(1);
    expect(store.toasts.map((toast) => toast.id)).toEqual([action]);
    vi.advanceTimersByTime(3999);
    expect(store.toasts).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(store.toasts).toHaveLength(0);
  });

  it("pauses every toast and resumes with what was left", () => {
    const store = useToastStore();
    const first = store.show("One");
    vi.advanceTimersByTime(1500);
    const second = store.show("Two", { action: { label: "Undo", run: vi.fn() } });
    vi.advanceTimersByTime(500);
    store.pause();
    vi.advanceTimersByTime(10_000);
    expect(store.toasts.map((toast) => toast.id)).toEqual([first, second]);
    store.resume();
    vi.advanceTimersByTime(1999);
    expect(store.toasts.map((toast) => toast.id)).toEqual([first, second]);
    vi.advanceTimersByTime(1);
    expect(store.toasts.map((toast) => toast.id)).toEqual([second]);
    vi.advanceTimersByTime(5499);
    expect(store.toasts.map((toast) => toast.id)).toEqual([second]);
    vi.advanceTimersByTime(1);
    expect(store.toasts).toHaveLength(0);
  });

  it("keeps a toast shown while paused paused until resumed", () => {
    const store = useToastStore();
    store.pause();
    const id = store.show("Added while paused");
    vi.advanceTimersByTime(5000);
    expect(store.toasts.map((toast) => toast.id)).toEqual([id]);
    store.resume();
    vi.advanceTimersByTime(3999);
    expect(store.toasts).toHaveLength(1);
    vi.advanceTimersByTime(1);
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

  it("keeps at most four visible and drops the oldest", () => {
    const store = useToastStore();
    for (let index = 0; index < 5; index += 1) {
      store.show(`Toast ${index}`, { duration: 0 });
    }
    expect(store.toasts).toHaveLength(4);
    expect(store.toasts[0]?.message).toBe("Toast 1");
    expect(store.toasts[3]?.message).toBe("Toast 4");
  });
});
