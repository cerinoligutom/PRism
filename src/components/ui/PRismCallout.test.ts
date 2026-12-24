import { CircleAlert, EyeOff, Info, TriangleAlert } from "@lucide/vue";
import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismCallout from "./PRismCallout.vue";

describe("PRismCallout", () => {
  it.each([
    ["info", Info],
    ["warning", TriangleAlert],
    ["danger", CircleAlert],
  ] as const)("uses the %s icon when none is given", (variant, icon) => {
    const wrapper = mount(PRismCallout, { props: { variant }, slots: { default: "Notice" } });
    expect(wrapper.classes()).toContain(`callout--${variant}`);
    expect(wrapper.findComponent(icon).exists()).toBe(true);
    expect(wrapper.text()).toBe("Notice");
  });

  it("uses the icon prop in place of the variant's icon", () => {
    const wrapper = mount(PRismCallout, {
      props: { variant: "info", icon: EyeOff },
      slots: { default: "Can't read it" },
    });
    expect(wrapper.findComponent(EyeOff).exists()).toBe(true);
    expect(wrapper.findComponent(Info).exists()).toBe(false);
  });

  it("renders actions only when that slot is used", () => {
    const plain = mount(PRismCallout, { slots: { default: "Notice" } });
    expect(plain.find(".callout__actions").exists()).toBe(false);
    const withAction = mount(PRismCallout, {
      slots: { default: "Notice", actions: '<button type="button">Try again</button>' },
    });
    expect(withAction.get(".callout__actions button").text()).toBe("Try again");
    expect(withAction.emitted()).toEqual({});
  });
});
