import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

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

  it("lets aria-disabled reach the button so it can keep the focus", () => {
    const wrapper = mount(PRismButton, {
      attrs: { "aria-disabled": "true" },
      slots: { default: "Open" },
    });
    expect(wrapper.get("button").attributes("aria-disabled")).toBe("true");
    expect(wrapper.get("button").attributes("disabled")).toBeUndefined();
  });
});
