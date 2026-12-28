import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";

import InboxRow from "@/components/inbox/InboxRow.vue";
import { GUIDE_PART_ORDER, GUIDE_PARTS } from "@/lib/guide";
import { useAppearanceStore } from "@/stores/appearance";
import GuideRow from "./GuideRow.vue";

function rowInert(wrapper: ReturnType<typeof mount>): boolean {
  return wrapper.get(".parts__row").attributes("inert") !== undefined;
}

const PART_SELECTORS = [
  ".row__dot",
  ".row__state",
  ".row__title-link",
  ".row__labels > :not(.row__labels__guard)",
  ".threads",
  ".faces",
  ".checks",
  ".row__standing",
  ".row__meta__repo",
  ".row__meta__author",
  ".row__meta__opened",
  ".row__meta__size",
  ".row__asks",
];

const RECTS: Record<string, [number, number, number, number]> = {
  ".parts": [0, 0, 1000, 220],
  ".row": [34, 34, 950, 90],
  ".row__main": [89, 43, 600, 42],
  ".row__title": [89, 43, 400, 21],
  ".row__labels": [400, 45, 80, 17],
  ".row__meta": [46, 66, 640, 18],
  ".row__meta__parts": [183, 66, 600, 18],
  ".row__signals": [700, 43, 340, 20],
  ".row__dot": [46, 43, 7, 7],
  ".row__state": [63, 45, 16, 16],
  ".row__title-link": [89, 43, 300, 21],
  ".label": [400, 45, 80, 17],
  ".threads": [700, 45, 132, 16],
  ".faces": [852, 43, 112, 20],
  ".checks": [984, 45, 70, 16],
  ".row__standing": [46, 66, 130, 17],
  ".row__meta__repo": [183, 66, 90, 18],
  ".row__meta__author": [280, 66, 50, 18],
  ".row__meta__opened": [340, 66, 100, 18],
  ".row__meta__size": [450, 66, 120, 18],
  ".row__asks": [89, 90, 800, 50],
};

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

const originalRect = HTMLElement.prototype.getBoundingClientRect;

function useMockRects(on = true, others: typeof RECTS = {}): void {
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (
    this: HTMLElement,
  ) {
    if (!on) return new DOMRect(0, 0, 0, 0);
    for (const [selector, [x, y, width, height]] of Object.entries({ ...RECTS, ...others })) {
      if (this.matches(selector)) return new DOMRect(x, y, width, height);
    }
    return new DOMRect(0, 0, 0, 0);
  });
}

async function mountRow() {
  const pinia = createPinia();
  setActivePinia(pinia);
  const wrapper = mount(GuideRow, { global: { plugins: [pinia] }, attachTo: document.body });
  await nextTick();
  return { wrapper, appearance: useAppearanceStore() };
}

describe("GuideRow", () => {
  beforeEach(() => {
    vi.restoreAllMocks();
    vi.stubGlobal("ResizeObserver", FakeResizeObserver);
    FakeResizeObserver.callbacks = [];
    document.body.innerHTML = "";
    useMockRects(true);
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
    document.body.innerHTML = "";
    HTMLElement.prototype.getBoundingClientRect = originalRect;
  });

  it("mounts the real InboxRow with every part selector present", async () => {
    const { wrapper } = await mountRow();
    const row = wrapper.get(".parts__row");
    expect(row.attributes("inert")).toBeDefined();
    expect(row.find(".row").exists()).toBe(true);
    for (const selector of PART_SELECTORS) {
      expect(row.findAll(selector).length, selector).toBeGreaterThan(0);
    }
    const inbox = wrapper.findComponent(InboxRow);
    expect(inbox.exists()).toBe(true);
    expect(inbox.props("open")).toBe(false);
    expect(inbox.props("compact")).toBe(false);
    expect(wrapper.find(".row--open").exists()).toBe(false);
    expect(wrapper.get(".row__title-link").text()).toBe("Cache GraphQL answers by cursor pair");
    expect(wrapper.get(".row__dot").classes()).toContain("new-dot");
  });

  it("gives the stage an accessible name and lists the explanations", async () => {
    const { wrapper } = await mountRow();
    const stage = wrapper.get(".parts");
    expect(stage.attributes("role")).toBe("img");
    const label = stage.attributes("aria-label") ?? "";
    expect(label).toContain("acme/web #482");
    expect(label).toContain("Cache GraphQL answers by cursor pair");
    expect(label).toContain("Changes requested");
    const items = wrapper.findAll(".parts__list li");
    expect(items).toHaveLength(GUIDE_PART_ORDER.length);
    items.forEach((item, index) => {
      const id = GUIDE_PART_ORDER[index];
      if (id === undefined) throw new Error("missing id");
      expect(item.get(".number").text()).toBe(String(index + 1));
      expect(item.text()).toContain(GUIDE_PARTS[id].name);
    });
    expect(rowInert(wrapper)).toBe(true);
  });

  it("shows the numbers only once measured and updates on resize", async () => {
    useMockRects(false);
    const { wrapper } = await mountRow();
    expect(wrapper.findAll(".parts__number")).toHaveLength(0);
    expect(wrapper.findAll(".parts__line")).toHaveLength(0);
    expect(wrapper.findAll(".parts__box")).toHaveLength(0);

    vi.restoreAllMocks();
    useMockRects(true);
    triggerResize();
    await nextTick();
    expect(wrapper.findAll(".parts__number")).toHaveLength(9);
    expect(wrapper.findAll(".parts__box")).toHaveLength(9);
    expect(wrapper.findAll(".parts__line")).toHaveLength(9);
    for (const number of wrapper.findAll(".parts__number")) {
      expect(number.attributes("aria-hidden")).toBe("true");
    }
  });

  it("measures again after the fonts are ready", async () => {
    useMockRects(false);
    let resolveFonts: () => void = () => undefined;
    const ready = new Promise<void>((resolve) => {
      resolveFonts = resolve;
    });
    Object.defineProperty(document, "fonts", {
      configurable: true,
      value: { ready },
    });
    const { wrapper } = await mountRow();
    expect(wrapper.findAll(".parts__number")).toHaveLength(0);
    vi.restoreAllMocks();
    useMockRects(true);
    resolveFonts();
    await flushPromises();
    await nextTick();
    expect(wrapper.findAll(".parts__number")).toHaveLength(9);
    Reflect.deleteProperty(document, "fonts");
  });

  it("leaves out a part that wrapped out of sight but still touches its line", async () => {
    vi.restoreAllMocks();
    useMockRects(true, { ".row__meta__size": [183, 83.5, 120, 18] });
    const { wrapper } = await mountRow();
    const about = wrapper.get('.parts__number[data-guide-part="about"]');
    expect(about.attributes("style")).toContain("top: 4.125rem");
  });

  it("marks the explanation and outlines its part both ways", async () => {
    const { wrapper } = await mountRow();
    const items = wrapper.findAll(".parts__list li");
    await items[1]?.trigger("mouseenter");
    expect(items[1]?.classes()).toContain("on");
    const firstOn = wrapper.get(".parts__box--on");
    expect(firstOn.attributes("style")).toContain("left: 3.75rem");
    await items[1]?.trigger("mouseleave");
    expect(wrapper.find(".parts__box--on").exists()).toBe(false);

    const boxes = wrapper.findAll(".parts__box--on");
    expect(boxes).toHaveLength(0);
    const outline = wrapper.findAll(".parts__box")[2];
    await outline?.trigger("mouseenter");
    expect(wrapper.findAll(".parts__list li")[2]?.classes()).toContain("on");
    const number = wrapper.findAll(".parts__number")[2];
    await number?.trigger("mouseenter");
    expect(wrapper.findAll(".parts__list li")[2]?.classes()).toContain("on");
  });

  it("follows the compact setting", async () => {
    const { wrapper, appearance } = await mountRow();
    expect(wrapper.findAll(".row__asks .ask")).toHaveLength(2);
    appearance.setDensity("compact");
    await nextTick();
    expect(wrapper.findComponent(InboxRow).props("compact")).toBe(true);
    expect(wrapper.findAll(".row__asks .ask")).toHaveLength(1);
  });
});
