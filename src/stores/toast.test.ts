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
