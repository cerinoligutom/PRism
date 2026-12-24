import { defineComponent, h, nextTick, ref, type Ref } from "vue";
import { mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { useJumpScroll, type JumpScrollController } from "./useJumpScroll";

interface Rect {
  left: number;
  top: number;
  width: number;
  height: number;
}

function rect({ left, top, width, height }: Rect): DOMRect {
  return new DOMRect(left, top, width, height);
}

async function harness(links: readonly { id: string }[]) {
  const controller: { api: JumpScrollController | null } = { api: null };
  const containerEl = ref<HTMLElement | null>(null);
  const Host = defineComponent({
    setup() {
      const linkList = ref(links) as Ref<readonly { id: string }[]>;
      controller.api = useJumpScroll({
        getContainer: () => containerEl.value,
        links: linkList,
      });
      return () =>
        h(
          "div",
          {
            ref: containerEl,
            class: "scroll",
          },
          [
            h(
              "nav",
              { class: "jump" },
              links.map((link) =>
                h(
                  "a",
                  {
                    key: link.id,
                    class: controller.api?.activeSection.value === link.id ? "on" : undefined,
                  },
                  link.id,
                ),
              ),
            ),
            ...links.map((link) =>
              h("section", {
                key: link.id,
                "data-jump-section": link.id,
              }),
            ),
          ],
        );
    },
  });
  const wrapper = mount(Host, { attachTo: document.body });
  await nextTick();
  return { wrapper, container: containerEl.value, api: controller.api };
}

function stubRect(el: Element | null, box: Rect): void {
  if (el === null) throw new Error("missing element");
  vi.spyOn(el, "getBoundingClientRect").mockReturnValue(rect(box));
}

describe("useJumpScroll", () => {
  beforeEach(() => {
    document.body.innerHTML = "";
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.useRealTimers();
    document.body.innerHTML = "";
  });

  it("marks the first section at the top and follows the one under the bar", async () => {
    const links = [{ id: "row" }, { id: "state" }, { id: "signals" }];
    const { container, api, wrapper } = await harness(links);
    if (container === null || api === null) throw new Error("missing harness");
    stubRect(container, { left: 0, top: 100, width: 800, height: 500 });
    const jump = container.querySelector(".jump");
    stubRect(jump, { left: 0, top: 100, width: 800, height: 40 });
    const sections = Array.from(container.querySelectorAll("[data-jump-section]"));
    stubRect(sections[0] ?? null, { left: 0, top: 140, width: 800, height: 200 });
    stubRect(sections[1] ?? null, { left: 0, top: 500, width: 800, height: 200 });
    stubRect(sections[2] ?? null, { left: 0, top: 900, width: 800, height: 200 });

    api.updateActiveSection();
    expect(api.activeSection.value).toBe("row");

    stubRect(sections[1] ?? null, { left: 0, top: 120, width: 800, height: 200 });
    api.updateActiveSection();
    expect(api.activeSection.value).toBe("state");
    wrapper.unmount();
  });

  it("scrolls to a section below the bar and pins it until the scroll settles", async () => {
    vi.useFakeTimers();
    const links = [{ id: "row" }, { id: "state" }, { id: "signals" }];
    const { container, api, wrapper } = await harness(links);
    if (container === null || api === null) throw new Error("missing harness");
    const scrollTo = vi.fn();
    Object.defineProperty(container, "scrollTo", { configurable: true, value: scrollTo });
    stubRect(container, { left: 0, top: 100, width: 800, height: 500 });
    stubRect(container.querySelector(".jump"), { left: 0, top: 100, width: 800, height: 40 });
    const sections = Array.from(container.querySelectorAll("[data-jump-section]"));
    stubRect(sections[0] ?? null, { left: 0, top: 140, width: 800, height: 200 });
    stubRect(sections[1] ?? null, { left: 0, top: 300, width: 800, height: 200 });
    stubRect(sections[2] ?? null, { left: 0, top: 900, width: 800, height: 200 });

    api.scrollToSection("signals");
    expect(scrollTo).toHaveBeenCalledWith({
      top: 900 - 100 - 40 - 8,
      behavior: "smooth",
    });
    expect(api.activeSection.value).toBe("signals");

    api.updateActiveSection();
    expect(api.activeSection.value).toBe("signals");

    api.cancelProgrammaticScroll();
    expect(api.activeSection.value).toBe("signals");
    wrapper.unmount();
  });

  it("marks the last section at the bottom and brings its link into view", async () => {
    const links = [{ id: "row" }, { id: "state" }, { id: "signals" }];
    const { container, api, wrapper } = await harness(links);
    if (container === null || api === null) throw new Error("missing harness");
    Object.defineProperty(container, "clientHeight", { configurable: true, value: 500 });
    Object.defineProperty(container, "scrollHeight", { configurable: true, value: 2000 });
    container.scrollTop = 1500;
    stubRect(container, { left: 0, top: 100, width: 800, height: 500 });
    const jump = container.querySelector<HTMLElement>(".jump");
    stubRect(jump, { left: 0, top: 100, width: 300, height: 40 });
    if (jump !== null) jump.style.paddingLeft = "12px";
    const sections = Array.from(container.querySelectorAll("[data-jump-section]"));
    for (const section of sections) {
      stubRect(section, { left: 0, top: 0, width: 800, height: 100 });
    }
    const anchors = Array.from(container.querySelectorAll("a"));
    anchors.forEach((anchor, index) => {
      stubRect(anchor, { left: 300 + index * 100, top: 108, width: 90, height: 24 });
    });

    api.onScroll();
    await nextTick();
    expect(api.activeSection.value).toBe("signals");
    expect(jump?.scrollLeft ?? 0).toBe(302);
    wrapper.unmount();
  });
});
