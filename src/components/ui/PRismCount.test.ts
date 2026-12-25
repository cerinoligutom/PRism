import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismCount from "./PRismCount.vue";

describe("PRismCount", () => {
  it("shows done out of all in its colour", () => {
    const wrapper = mount(PRismCount, { props: { count: { done: 1200, total: 1300, tone: "stop" } } });
    expect(wrapper.text()).toBe("1,200/1,300");
    expect(wrapper.classes()).toContain("tone--stop");
  });

  it("stays grey without a colour", () => {
    const wrapper = mount(PRismCount, { props: { count: { done: 1, total: 3, tone: null } } });
    expect(wrapper.classes()).toEqual(["count"]);
  });
});
