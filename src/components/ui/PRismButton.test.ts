import { mount } from "@vue/test-utils";
import { describe, expect, it, vi } from "vitest";

import PRismButton from "./PRismButton.vue";

describe("PRismButton", () => {
  it("adds the quiet class only when asked", () => {
    const plain = mount(PRismButton, { props: { variant: "ghost" }, slots: { default: "Open" } });
    expect(plain.get("button").classes()).not.toContain("btn-quiet");
    const quiet = mount(PRismButton, {
      props: { variant: "ghost", quiet: true },
      slots: { default: "Open" },
    });
    expect(quiet.get("button").classes()).toContain("btn-quiet");
    expect(quiet.get("button").classes()).toContain("btn-ghost");
  });

  it("ignores clicks while it is busy and stays focusable", async () => {
    const onClick = vi.fn();
    const wrapper = mount(PRismButton, {
      props: { busy: true },
      attrs: { onClick },
      slots: { default: "Sync now" },
    });
    const button = wrapper.get("button");
    await button.trigger("click");
    expect(onClick).not.toHaveBeenCalled();
    expect(button.attributes("disabled")).toBeUndefined();
    expect(button.attributes("aria-busy")).toBe("true");
    expect(button.find(".icon--spin").exists()).toBe(true);
    await wrapper.setProps({ busy: false });
    await button.trigger("click");
    expect(onClick).toHaveBeenCalledTimes(1);
  });

  it("lets aria-disabled reach the button so it can keep the focus", () => {
    const wrapper = mount(PRismButton, {
      attrs: { "aria-disabled": "true" },
      slots: { default: "Open" },
    });
    expect(wrapper.get("button").attributes("aria-disabled")).toBe("true");
    expect(wrapper.get("button").attributes("disabled")).toBeUndefined();
  });
});
