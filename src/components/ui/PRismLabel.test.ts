import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismLabel from "./PRismLabel.vue";

describe("PRismLabel", () => {
  it("uses the label colour and shows its name", () => {
    const wrapper = mount(PRismLabel, {
      props: { name: "Self Merge", color: "000000" },
    });
    const label = wrapper.get(".label");
    expect(label.text()).toBe("Self Merge");
    expect(label.attributes("style")).toContain("--label: #000000");
    expect(label.classes()).not.toContain("label--quiet");
  });

  it("leaves the fill off a quiet label", () => {
    const wrapper = mount(PRismLabel, {
      props: { name: "Needs tests", color: "00aa00", quiet: true },
    });
    const label = wrapper.get(".label");
    expect(label.classes()).toContain("label--quiet");
    expect(label.attributes("style")).toContain("--label: #00aa00");
  });
});
