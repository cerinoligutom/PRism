import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismRing from "./PRismRing.vue";

describe("PRismRing", () => {
  it("shows only the track when there is no total", () => {
    const wrapper = mount(PRismRing, { props: { done: 0, total: 0 } });
    expect(wrapper.attributes("aria-hidden")).toBe("true");
    expect(wrapper.find(".check-ring__track").exists()).toBe(true);
    expect(wrapper.find(".check-ring__done").exists()).toBe(false);
  });

  it("draws the finished part with a minimum stub", () => {
    const wrapper = mount(PRismRing, { props: { done: 8, total: 14 } });
    const done = wrapper.get(".check-ring__done");
    expect(done.attributes("stroke-dasharray")).toBe("23.34 40.84");

    const stub = mount(PRismRing, { props: { done: 0, total: 9 } });
    expect(stub.get(".check-ring__done").attributes("stroke-dasharray")).toBe("2.45 40.84");
  });

  it("comes in two sizes", () => {
    expect(mount(PRismRing, { props: { done: 1, total: 2 } }).classes()).not.toContain("check-ring--sm");
    expect(mount(PRismRing, { props: { done: 1, total: 2, size: 12 } }).classes()).toContain("check-ring--sm");
  });
});
