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

describe("PRismToastViewport", () => {
  let wrapper: ReturnType<typeof mount> | null = null;

  beforeEach(() => {
    setActivePinia(createPinia());
    vi.useFakeTimers();
    wrapper = mount(PRismToastViewport, { attachTo: document.body });
  });

  afterEach(() => {
    wrapper?.unmount();
    wrapper = null;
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

  it("pauses all toasts while the pointer is over them", async () => {
    const store = useToastStore();
    store.show("First");
    store.show("Second");
    await nextTick();
    const stack = stackElement();
    vi.advanceTimersByTime(1000);
    stack.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
    await nextTick();
    vi.advanceTimersByTime(10_000);
    expect(store.toasts).toHaveLength(2);
    stack.dispatchEvent(new PointerEvent("pointerleave"));
    await nextTick();
    vi.advanceTimersByTime(2999);
    expect(store.toasts).toHaveLength(2);
    vi.advanceTimersByTime(1);
    expect(store.toasts).toHaveLength(0);
  });

  it("pauses all toasts while focus is inside them", async () => {
    const store = useToastStore();
    store.show("First");
    await nextTick();
    const stack = stackElement();
    const close = document.body.querySelector<HTMLButtonElement>(".toast-item__close");
    if (close === null) throw new Error("missing close button");
    vi.advanceTimersByTime(1000);
    close.dispatchEvent(new FocusEvent("focusin", { bubbles: true }));
    await nextTick();
    vi.advanceTimersByTime(10_000);
    expect(store.toasts).toHaveLength(1);
    close.dispatchEvent(new FocusEvent("focusout", { bubbles: true }));
    await nextTick();
    vi.advanceTimersByTime(2999);
    expect(store.toasts).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(store.toasts).toHaveLength(0);
    expect(stack.isConnected).toBe(true);
  });

  it("goes on when the toast under the pointer and focus was dismissed", async () => {
    const store = useToastStore();
    store.show("First");
    store.show("Second");
    await nextTick();
    const close = document.body.querySelector<HTMLButtonElement>(".toast-item__close");
    close?.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
    close?.dispatchEvent(new FocusEvent("focusin", { bubbles: true }));
    await nextTick();
    close?.click();
    await nextTick();
    expect(store.toasts.map((toast) => toast.message)).toEqual(["Second"]);
    vi.advanceTimersByTime(4000);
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
