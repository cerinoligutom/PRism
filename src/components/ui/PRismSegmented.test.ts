import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismSegmented from "./PRismSegmented.vue";

const OPTIONS = [
  { value: "all", label: "Everything" },
  { value: "needs_you", label: "Still needs you" },
];

describe("PRismSegmented", () => {
  it("renders its options without icons and emits the chosen one", async () => {
    const wrapper = mount(PRismSegmented, {
      props: { modelValue: "all", options: OPTIONS, ariaLabel: "Activity filter" },
    });
    const root = wrapper.get(".segmented");
    expect(root.attributes("aria-label")).toBe("Activity filter");
    expect(root.classes()).not.toContain("segmented--sm");
    const items = wrapper.findAll('[role="radio"]');
    expect(items.map((item) => item.text())).toEqual(["Everything", "Still needs you"]);
    expect(wrapper.findAll(".segmented .ico")).toHaveLength(0);
    await items[1]?.trigger("click");
    expect(wrapper.emitted("update:modelValue")?.[0]).toEqual(["needs_you"]);
  });

  it("gets its small class with size sm", () => {
    const wrapper = mount(PRismSegmented, {
      props: { modelValue: "all", options: OPTIONS, size: "sm" },
    });
    expect(wrapper.get(".segmented").classes()).toContain("segmented--sm");
  });
});
