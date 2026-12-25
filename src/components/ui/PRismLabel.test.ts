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
  });
});
