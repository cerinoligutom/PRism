import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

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
});
