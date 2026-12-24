import { h, type VNode } from "vue";
import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismField from "./PRismField.vue";

interface SlotProps {
  readonly id: string;
  readonly describedBy?: string;
  readonly invalid: boolean;
}

function inputSlot(slotProps: SlotProps): VNode {
  return h("input", {
    id: slotProps.id,
    "aria-describedby": slotProps.describedBy,
    "aria-invalid": slotProps.invalid ? "true" : undefined,
  });
}

function mountField(props: { label: string; help?: string; error?: string | null }) {
  return mount(PRismField, {
    props,
    slots: { default: inputSlot },
  });
}

describe("PRismField", () => {
  it("connects the label to the input and describes it with the help text", () => {
    const wrapper = mountField({ label: "Name", help: "Without a name PRism shows the login." });
    const label = wrapper.get("label");
    const input = wrapper.get("input");
    const help = wrapper.get(".field__help");
    expect(label.text()).toBe("Name");
    expect(label.attributes("for")).toBe(input.attributes("id"));
    expect(help.text()).toBe("Without a name PRism shows the login.");
    expect(input.attributes("aria-describedby")).toBe(help.attributes("id"));
    expect(input.attributes("aria-invalid")).toBeUndefined();
    expect(wrapper.find('[role="alert"]').exists()).toBe(false);
    expect(wrapper.emitted()).toEqual({});
  });

  it("puts the error in place of the help and marks the input invalid", () => {
    const wrapper = mountField({
      label: "Name",
      help: "Without a name PRism shows the login.",
      error: "Give the view a name.",
    });
    const input = wrapper.get("input");
    const error = wrapper.get('[role="alert"]');
    expect(wrapper.find(".field__help").exists()).toBe(false);
    expect(error.text()).toBe("Give the view a name.");
    expect(error.classes()).toContain("field__error");
    expect(input.attributes("aria-describedby")).toBe(error.attributes("id"));
    expect(input.attributes("aria-invalid")).toBe("true");
  });

  it("leaves the input undescribed when there is no help or error", () => {
    const wrapper = mountField({ label: "Name" });
    expect(wrapper.get("input").attributes("aria-describedby")).toBeUndefined();
    expect(wrapper.get("input").attributes("aria-invalid")).toBeUndefined();
  });

  it("treats an empty error as no error", () => {
    const wrapper = mountField({ label: "Name", help: "Help", error: "" });
    expect(wrapper.find('[role="alert"]').exists()).toBe(false);
    expect(wrapper.get(".field__help").text()).toBe("Help");
  });
});
