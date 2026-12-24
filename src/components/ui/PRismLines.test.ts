import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismLines from "./PRismLines.vue";

describe("PRismLines", () => {
  it("shows both numbers, and reads them as words", () => {
    const wrapper = mount(PRismLines, { props: { added: 1290, removed: 22 } });
    expect(wrapper.get(".lines__added").text()).toBe("+1,290");
    expect(wrapper.get(".lines__removed").text()).toBe("-22");
    expect(wrapper.get(".sr-only").text()).toBe("1,290 lines added, 22 removed");
    expect(wrapper.find(".lines__blocks").exists()).toBe(false);
  });

  it("draws the five blocks when asked", () => {
    const wrapper = mount(PRismLines, { props: { added: 847, removed: 203, blocks: true } });
    expect(wrapper.findAll(".lines__blocks i")).toHaveLength(5);
    expect(wrapper.findAll(".lines__block--added")).toHaveLength(4);
  });
});
