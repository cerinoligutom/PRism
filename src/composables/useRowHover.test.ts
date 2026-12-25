import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { useRowHover } from "./useRowHover";

/** Like a row: the icon is replaced by one with a tooltip once the mouse is on it. */
const TestRow = defineComponent({
  setup() {
    const { hovered, onMouseenter, onMouseleave } = useRowHover();
    return () =>
      h("article", { onMouseenter, onMouseleave }, [
        hovered.value ? h("i", { key: "with", class: "with-tooltip" }) : h("i", { key: "bare" }),
      ]);
  },
});

function moveTo(x: number, y: number): void {
  window.dispatchEvent(new MouseEvent("mousemove", { clientX: x, clientY: y }));
}

describe("useRowHover", () => {
  let moves: PointerEvent[] = [];
  const remember = (event: Event): void => {
    moves.push(event as PointerEvent);
  };

  beforeEach(() => {
    moves = [];
    vi.spyOn(document, "elementFromPoint").mockImplementation(() => document.querySelector("i"));
    document.addEventListener("pointermove", remember);
  });

  afterEach(() => {
    document.removeEventListener("pointermove", remember);
    vi.restoreAllMocks();
    document.body.innerHTML = "";
  });

  it("knows whether the mouse is on the row", async () => {
    const wrapper = mount(TestRow, { attachTo: document.body });
    expect(wrapper.find(".with-tooltip").exists()).toBe(false);
    await wrapper.trigger("mouseenter", { clientX: 30, clientY: 40 });
    expect(wrapper.find(".with-tooltip").exists()).toBe(true);
    await wrapper.trigger("mouseleave");
    expect(wrapper.find(".with-tooltip").exists()).toBe(false);
  });

  it("repeats the move for the icon that came in under the mouse", async () => {
    const wrapper = mount(TestRow, { attachTo: document.body });
    moveTo(5, 5);
    await wrapper.trigger("mouseenter", { clientX: 30, clientY: 40 });
    await nextTick();
    expect(moves).toHaveLength(1);
    expect((moves[0]?.target as HTMLElement).className).toBe("with-tooltip");
    expect(moves[0]).toMatchObject({ clientX: 30, clientY: 40, pointerType: "mouse" });
  });

  it("gives way to the next row when the browser doesn't say that the mouse left", async () => {
    const first = mount(TestRow, { attachTo: document.body });
    const second = mount(TestRow, { attachTo: document.body });
    await first.trigger("mouseenter", { clientX: 30, clientY: 40 });
    await second.trigger("mouseenter", { clientX: 30, clientY: 40 });
    expect(first.find(".with-tooltip").exists()).toBe(false);
    expect(second.find(".with-tooltip").exists()).toBe(true);
  });

  it("ends as soon as the mouse is over something else", async () => {
    const wrapper = mount(TestRow, { attachTo: document.body });
    await wrapper.trigger("mouseenter", { clientX: 30, clientY: 40 });
    await wrapper.get("i").trigger("mouseover");
    expect(wrapper.find(".with-tooltip").exists()).toBe(true);
    document.body.dispatchEvent(new MouseEvent("mouseover", { bubbles: true }));
    await nextTick();
    expect(wrapper.find(".with-tooltip").exists()).toBe(false);
  });

  it("repeats the move once, also when the browser reports the row again", async () => {
    const wrapper = mount(TestRow, { attachTo: document.body });
    moveTo(5, 5);
    await wrapper.trigger("mouseenter", { clientX: 30, clientY: 40 });
    await wrapper.trigger("mouseenter", { clientX: 30, clientY: 40 });
    await nextTick();
    expect(moves).toHaveLength(1);
  });

  it("stays quiet when the list scrolled under a mouse that didn't move", async () => {
    const wrapper = mount(TestRow, { attachTo: document.body });
    moveTo(30, 40);
    await wrapper.trigger("mouseenter", { clientX: 30, clientY: 40 });
    await nextTick();
    expect(wrapper.find(".with-tooltip").exists()).toBe(true);
    expect(moves).toHaveLength(0);
  });
});
