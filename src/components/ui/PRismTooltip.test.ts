import { mount, type VueWrapper } from "@vue/test-utils";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import PRismTooltip from "./PRismTooltip.vue";

describe("PRismTooltip", () => {
  it("renders only the slot when disabled", () => {
    const wrapper = mount(PRismTooltip, {
      props: { text: "Help", disabled: true, asChild: true },
      slots: { default: '<button type="button">Trigger</button>' },
    });
    expect(wrapper.find("button").text()).toBe("Trigger");
    expect(wrapper.findComponent({ name: "TooltipRoot" }).exists()).toBe(false);
    expect(wrapper.findComponent({ name: "TooltipProvider" }).exists()).toBe(false);
  });

  it("wraps the trigger when enabled", () => {
    const wrapper = mount(PRismTooltip, {
      props: { text: "Help", disabled: false, asChild: true },
      slots: { default: '<button type="button">Trigger</button>' },
    });
    expect(wrapper.find("button").text()).toBe("Trigger");
    expect(wrapper.findComponent({ name: "TooltipRoot" }).exists()).toBe(true);
    expect(wrapper.findComponent({ name: "TooltipProvider" }).exists()).toBe(true);
  });

  describe("once the pointer is on it", () => {
    let wrapper: VueWrapper;

    beforeEach(() => {
      vi.useFakeTimers();
    });

    afterEach(() => {
      wrapper.unmount();
      vi.useRealTimers();
    });

    async function open(props: Record<string, unknown>): Promise<Element> {
      wrapper = mount(PRismTooltip, {
        props: { ...props, asChild: true },
        slots: { default: "<i>Icon</i>" },
        attachTo: document.body,
      });
      await wrapper.get("i").trigger("pointermove");
      await vi.advanceTimersByTimeAsync(200);
      const content = document.body.querySelector(".prism-tooltip__content");
      if (content === null) throw new Error("No tooltip");
      return content;
    }

    it("shows plain text", async () => {
      const content = await open({ text: "Help" });
      expect(content.querySelector(".tip-text")).toBeNull();
      expect(content.textContent).toContain("Help");
    });

    it("opens above what it explains", async () => {
      const content = await open({ text: "Help" });
      expect(content.getAttribute("data-side")).toBe("top");
    });

    it("closes as soon as the pointer leaves, because it lies over the line above", async () => {
      await open({ text: "Help" });
      await wrapper.get("i").trigger("pointerleave");
      expect(document.body.querySelector(".prism-tooltip__content")).toBeNull();
    });

    it("shows a title and a note around the text", async () => {
      const content = await open({ title: "Draft", text: "Not ready.", note: "Since today" });
      const parts = [...content.querySelectorAll(".tip-text > *")].slice(0, 3);
      expect(parts.map((part) => part.textContent)).toEqual(["Draft", "Not ready.", "Since today"]);
    });
  });
});
