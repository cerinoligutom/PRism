import { afterEach, describe, expect, it } from "vitest";
import { mount, type VueWrapper } from "@vue/test-utils";
import { nextTick } from "vue";

import PRismSelect from "./PRismSelect.vue";

const OPTIONS = [
  { value: "updated", label: "Recently updated" },
  { value: "newest", label: "Newest" },
];

const mounted: VueWrapper[] = [];

function mountSelect(props: Partial<InstanceType<typeof PRismSelect>["$props"]> = {}) {
  const wrapper = mount(PRismSelect, {
    props: {
      modelValue: "updated",
      options: OPTIONS,
      ariaLabel: "Sort pull requests",
      ...props,
    },
    attachTo: document.body,
  });
  mounted.push(wrapper);
  return wrapper;
}

describe("PRismSelect", () => {
  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("renders the chosen option as a normal select", async () => {
    const wrapper = mountSelect();
    await nextTick();
    const trigger = wrapper.get(".select");
    expect(trigger.attributes("aria-label")).toBe("Sort pull requests");
    expect(trigger.text()).toContain("Recently updated");
    expect(trigger.classes()).not.toContain("select--sm");
  });

  it("gets its small class with size sm", () => {
    const wrapper = mountSelect({ size: "sm" });
    expect(wrapper.get(".select").classes()).toContain("select--sm");
  });

  it("disables the trigger and keeps the chosen option", async () => {
    const wrapper = mountSelect({ disabled: true });
    await nextTick();
    const trigger = wrapper.get(".select");
    expect(trigger.attributes("disabled")).toBeDefined();
    expect(trigger.text()).toContain("Recently updated");
  });
});
