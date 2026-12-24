import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismAvatar from "./PRismAvatar.vue";
import PRismTooltip from "./PRismTooltip.vue";

describe("PRismAvatar", () => {
  it("renders initials without a tooltip when tooltip is null", () => {
    const wrapper = mount(PRismAvatar, {
      props: { login: "ada", avatarUrl: null, tooltip: null },
    });
    expect(wrapper.text()).toBe("AD");
    expect(wrapper.findAllComponents(PRismTooltip)).toHaveLength(0);
  });

  it("renders the real picture when there is an avatar URL", () => {
    const wrapper = mount(PRismAvatar, {
      props: {
        login: "ada",
        avatarUrl: "data:image/svg+xml,ada",
        tooltip: null,
      },
    });
    const img = wrapper.get("img");
    expect(img.attributes("src")).toBe("data:image/svg+xml,ada");
    expect(img.attributes("alt")).toBe("ada");
  });

  it("falls back to initials when the picture fails", async () => {
    const wrapper = mount(PRismAvatar, {
      props: {
        login: "ada",
        avatarUrl: "data:image/svg+xml,broken",
        tooltip: null,
      },
    });
    await wrapper.get("img").trigger("error");
    expect(wrapper.text()).toBe("AD");
  });

  it("wraps the avatar in a tooltip when one is wanted", () => {
    const wrapper = mount(PRismAvatar, {
      props: { login: "ada", avatarUrl: null, tooltip: "Ada Lovelace" },
    });
    expect(wrapper.findAllComponents(PRismTooltip)).toHaveLength(1);
  });
});
