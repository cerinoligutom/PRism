import { nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { useToastStore } from "@/stores/toast";
import PRismToastViewport from "./PRismToastViewport.vue";

function stackElement(): HTMLElement {
  const stack = document.body.querySelector<HTMLElement>(".toast-stack");
  if (stack === null) throw new Error("missing toast stack");
  return stack;
}

function viewportElement(): HTMLElement {
  const viewport = document.body.querySelector<HTMLElement>(".toast-viewport");
  if (viewport === null) throw new Error("missing toast viewport");
  return viewport;
}

describe("PRismToastViewport", () => {
  let wrapper: ReturnType<typeof mount> | null = null;
  let setHover: (hovered: boolean) => void = () => undefined;

  beforeEach(() => {
    setActivePinia(createPinia());
    vi.useFakeTimers();
    wrapper = mount(PRismToastViewport, { attachTo: document.body });
    const matches = vi.spyOn(viewportElement(), "matches").mockReturnValue(false);
    setHover = (hovered) => {
      matches.mockReturnValue(hovered);
    };
  });

  afterEach(() => {
    wrapper?.unmount();
    wrapper = null;
    vi.restoreAllMocks();
    vi.useRealTimers();
    document.body.innerHTML = "";
  });

  it("keeps the live region in place while empty and gives single toasts no role", async () => {
    const stack = stackElement();
    expect(stack.getAttribute("role")).toBe("status");
    expect(stack.getAttribute("aria-live")).toBe("polite");
    expect(stack.children).toHaveLength(0);

    const store = useToastStore();
    store.show("Archived acme/web #482");
    await nextTick();
    const item = document.body.querySelector(".toast-item");
    expect(item).not.toBeNull();
    expect(item?.hasAttribute("role")).toBe(false);
    expect(stackElement().getAttribute("role")).toBe("status");
    expect(stackElement().getAttribute("aria-live")).toBe("polite");
  });

  it("counts down every 250 ms and removes a toast after its duration", async () => {
    const store = useToastStore();
    store.show("First", { duration: 1000 });
    await nextTick();
    vi.advanceTimersByTime(999);
    expect(store.toasts).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(store.toasts).toHaveLength(0);
  });

  it("gives the focus back when a button takes its toast away", async () => {
    const before = document.createElement("button");
    document.body.append(before);
    before.focus();
    const store = useToastStore();
    store.show("Archived acme/web #482", { action: { label: "Undo", run: () => undefined } });
    await nextTick();
    const undo = document.body.querySelector<HTMLElement>(".toast-item__action");
    undo?.focus();
    undo?.click();
    await nextTick();
    await nextTick();
    expect(document.activeElement).toBe(before);
  });

  it("does not run an interval while there are no toasts", async () => {
    const store = useToastStore();
    expect(vi.getTimerCount()).toBe(0);
    store.show("First");
    await nextTick();
    expect(vi.getTimerCount()).toBe(1);
    vi.advanceTimersByTime(4000);
    await nextTick();
    expect(store.toasts).toHaveLength(0);
    expect(vi.getTimerCount()).toBe(0);
  });

  it("pauses all toasts while the pointer is over them", async () => {
    const store = useToastStore();
    store.show("First");
    store.show("Second");
    await nextTick();
    setHover(true);
    vi.advanceTimersByTime(10_000);
    expect(store.toasts).toHaveLength(2);
    setHover(false);
    vi.advanceTimersByTime(3999);
    expect(store.toasts).toHaveLength(2);
    vi.advanceTimersByTime(1);
    expect(store.toasts).toHaveLength(0);
  });

  it("pauses all toasts while focus is inside them", async () => {
    const store = useToastStore();
    store.show("First");
    await nextTick();
    const close = document.body.querySelector<HTMLButtonElement>(".toast-item__close");
    if (close === null) throw new Error("missing close button");
    close.focus();
    vi.advanceTimersByTime(10_000);
    expect(store.toasts).toHaveLength(1);
    close.blur();
    vi.advanceTimersByTime(3999);
    expect(store.toasts).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(store.toasts).toHaveLength(0);
    expect(stackElement().isConnected).toBe(true);
  });

  it("goes on when the toast under the pointer was dismissed", async () => {
    const store = useToastStore();
    setHover(true);
    store.show("First");
    store.show("Second");
    await nextTick();
    vi.advanceTimersByTime(2000);
    const close = document.body.querySelector<HTMLButtonElement>(".toast-item__close");
    if (close === null) throw new Error("missing close button");
    close.click();
    await nextTick();
    expect(store.toasts.map((toast) => toast.message)).toEqual(["Second"]);
    setHover(false);
    vi.advanceTimersByTime(3999);
    expect(store.toasts.map((toast) => toast.message)).toEqual(["Second"]);
    vi.advanceTimersByTime(1);
    expect(store.toasts).toHaveLength(0);
  });

  it("runs the action and dismisses that toast", async () => {
    const store = useToastStore();
    const run = vi.fn();
    store.show("Archived acme/web #482", { action: { label: "Undo", run } });
    await nextTick();
    const action = document.body.querySelector<HTMLButtonElement>(".toast-item__action");
    action?.click();
    expect(run).toHaveBeenCalledOnce();
    expect(store.toasts).toHaveLength(0);
  });
});
