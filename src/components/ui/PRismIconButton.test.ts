import { mount } from "@vue/test-utils";
import { describe, expect, it, vi } from "vitest";

import PRismIconButton from "./PRismIconButton.vue";

const OPEN_TOOLTIP = {
  template: '<div><slot /><div class="tip"><slot name="content" /></div></div>',
};

describe("PRismIconButton", () => {
  it("names the button after its label", () => {
    const wrapper = mount(PRismIconButton, { props: { label: "Copy link" } });
    expect(wrapper.get("button").attributes("aria-label")).toBe("Copy link");
  });

  it("hands attributes and listeners on to the button", async () => {
    const onClick = vi.fn();
    const wrapper = mount(PRismIconButton, {
      props: { label: "Move up" },
      attrs: { "data-dir": "up", onClick },
    });
    const button = wrapper.get("button");
    await button.trigger("click");
    expect(button.attributes("data-dir")).toBe("up");
    expect(onClick).toHaveBeenCalledOnce();
  });

  it("shows its label and its key as the tooltip", () => {
    const wrapper = mount(PRismIconButton, {
      props: { label: "Close", shortcut: "Esc" },
      global: { stubs: { PRismTooltip: OPEN_TOOLTIP } },
    });
    expect(wrapper.get(".tip").text()).toMatch(/^Close\s+Esc$/);
    expect(wrapper.get(".tip kbd").text()).toBe("Esc");
    expect(wrapper.get("button").attributes("aria-keyshortcuts")).toBe("Esc");
  });

  it("mentions no key when there's none", () => {
    const wrapper = mount(PRismIconButton, {
      props: { label: "Copy link" },
      global: { stubs: { PRismTooltip: OPEN_TOOLTIP } },
    });
    expect(wrapper.find(".tip kbd").exists()).toBe(false);
    expect(wrapper.get("button").attributes("aria-keyshortcuts")).toBeUndefined();
  });

  it("hands quiet on to the button", () => {
    const wrapper = mount(PRismIconButton, {
      props: { label: "Move up", quiet: true },
    });
    expect(wrapper.get("button").classes()).toContain("btn-quiet");
  });
});
