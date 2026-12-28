import { mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { defineComponent, h, nextTick, ref, type Ref } from "vue";

import { useWidth } from "./useWidth";

class FakeResizeObserver {
  static callbacks: ResizeObserverCallback[] = [];
  constructor(callback: ResizeObserverCallback) {
    FakeResizeObserver.callbacks.push(callback);
  }
  observe(): void {}
  unobserve(): void {}
  disconnect(): void {}
  takeRecords(): ResizeObserverEntry[] {
    return [];
  }
}

function triggerResize(): void {
  for (const callback of FakeResizeObserver.callbacks) {
    callback([], {} as ResizeObserver);
  }
}

function mockWidth(width: number): void {
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue(
    new DOMRect(0, 0, width, 100),
  );
}

let width: Readonly<Ref<number>> | undefined;
let initialWidth = -1;

const Box = defineComponent({
  setup() {
    const element = ref<HTMLElement | null>(null);
    width = useWidth(element);
    initialWidth = width.value;
    return () => h("div", { ref: element }, "Box");
  },
});

describe("useWidth", () => {
  beforeEach(() => {
    FakeResizeObserver.callbacks = [];
    vi.stubGlobal("ResizeObserver", FakeResizeObserver);
    mockWidth(1000);
  });

  afterEach(() => {
    document.documentElement.style.removeProperty("font-size");
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it("is 0 before it's mounted", () => {
    const wrapper = mount(Box);
    expect(initialWidth).toBe(0);
    wrapper.unmount();
  });

  it("measures when it's mounted", async () => {
    const wrapper = mount(Box);
    await nextTick();
    expect(width?.value).toBe(1000);
    wrapper.unmount();
  });

  it("measures again when the observer calls", async () => {
    const wrapper = mount(Box);
    await nextTick();
    mockWidth(600);
    triggerResize();
    await nextTick();
    expect(width?.value).toBe(600);
    wrapper.unmount();
  });

  it("measures in the default text size at Extra large", async () => {
    document.documentElement.style.fontSize = "20px";
    const wrapper = mount(Box);
    await nextTick();
    expect(width?.value).toBe(800);
    wrapper.unmount();
  });
});
