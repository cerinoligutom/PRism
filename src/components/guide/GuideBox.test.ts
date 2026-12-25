import { h } from "vue";
import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import GuideBox from "./GuideBox.vue";
import GuideLine from "./GuideLine.vue";

describe("GuideBox", () => {
  it("renders a head, lines as a definition list and a foot", () => {
    const wrapper = mount(GuideBox, {
      props: { head: "The icon", foot: "A foot." },
      slots: {
        default: () =>
          h(GuideLine, { text: "Open, **ready**.", short: "Open" }, () => h("span", "icon")),
      },
    });
    expect(wrapper.get(".box__head").text()).toBe("The icon");
    expect(wrapper.find("dl").exists()).toBe(true);
    expect(wrapper.get("dt").text()).toContain("icon");
    expect(wrapper.get("dt").text()).toContain("Open");
    expect(wrapper.get("dd").text()).toBe("Open, ready.");
    expect(wrapper.get("dd b").text()).toBe("ready");
    expect(wrapper.get(".box__foot").text()).toBe("A foot.");
  });

  it("hands the body over unwrapped when plain", () => {
    const wrapper = mount(GuideBox, {
      props: { body: "plain" },
      slots: { default: '<ul class="mine"><li>One</li></ul>' },
    });
    expect(wrapper.find("dl").exists()).toBe(false);
    expect(wrapper.get("ul.mine").text()).toBe("One");
  });

  it("renders a foot slot when there is one", () => {
    const wrapper = mount(GuideBox, {
      slots: {
        default: () =>
          h(GuideLine, { text: "One." }, () => h("span", "dot")),
        foot: () => h("a", { href: "/settings/inbox" }, "Inbox and notifications"),
      },
    });
    expect(wrapper.get(".box__foot a").text()).toBe("Inbox and notifications");
  });
});
