import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismMeter from "./PRismMeter.vue";

describe("PRismMeter", () => {
  it("draws a part with its count and skips zero parts", () => {
    const wrapper = mount(PRismMeter, {
      props: {
        parts: [
          { kind: "you", count: 3 },
          { kind: "open", count: 0 },
          { kind: "resolved", count: 2 },
        ],
      },
    });
    expect(wrapper.attributes("aria-hidden")).toBe("true");
    expect(wrapper.findAll("i")).toHaveLength(2);
    expect(wrapper.get(".meter__you").attributes("style")).toContain("flex-grow: 3");
    expect(wrapper.find(".meter__open").exists()).toBe(false);
    expect(wrapper.get(".meter__resolved").attributes("style")).toContain("flex-grow: 2");
  });

  it("draws nothing without parts", () => {
    const wrapper = mount(PRismMeter, { props: { parts: [] } });
    expect(wrapper.findAll("i")).toHaveLength(0);
    expect(wrapper.text()).toBe("");
  });

  it("takes its size and length from its props", () => {
    const wrapper = mount(PRismMeter, {
      props: { parts: [{ kind: "finished", count: 4 }], size: "pane", length: 0.5 },
    });
    expect(wrapper.classes()).toContain("meter--pane");
    expect(wrapper.attributes("style")).toContain("--length: 0.5");
    expect(wrapper.find(".meter__finished").exists()).toBe(true);
  });
});
