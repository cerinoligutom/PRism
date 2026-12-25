import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import { tooltipOf } from "@/testing/tooltips";
import PRismLines from "./PRismLines.vue";

describe("PRismLines", () => {
  it("shows both numbers, and reads them as words", () => {
    const wrapper = mount(PRismLines, { props: { added: 1290, removed: 22 } });
    expect(wrapper.get(".lines__added").text()).toBe("+1,290");
    expect(wrapper.get(".lines__removed").text()).toBe("-22");
    expect(wrapper.get(".sr-only").text()).toBe("1,290 lines added, 22 removed");
    expect(wrapper.find(".lines__blocks").exists()).toBe(false);
  });

  it("says it in a tooltip only when active", () => {
    const idle = mount(PRismLines, { props: { added: 1, removed: 0 } });
    expect(tooltipOf(idle, ".lines").disabled).toBe(true);
    const active = mount(PRismLines, { props: { added: 1, removed: 0, active: true } });
    expect(tooltipOf(active, ".lines")).toMatchObject({
      text: "1 line added, 0 removed",
      disabled: false,
    });
  });

  it("draws the five blocks when asked", () => {
    const wrapper = mount(PRismLines, { props: { added: 847, removed: 203, blocks: true } });
    expect(wrapper.findAll(".lines__blocks i")).toHaveLength(5);
    expect(wrapper.findAll(".lines__block--added")).toHaveLength(4);
  });
});
