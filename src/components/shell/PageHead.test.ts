import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PageHead from "./PageHead.vue";

describe("PageHead", () => {
  it("renders the title, summary and controls in one head", () => {
    const wrapper = mount(PageHead, {
      props: { title: "Inbox", summary: "1 needs you" },
      slots: { default: '<button type="button">View options</button>' },
    });
    expect(wrapper.get("h1").text()).toBe("Inbox");
    expect(wrapper.get(".page-head__summary").text()).toBe("1 needs you");
    expect(wrapper.get(".page-head__tools button").text()).toBe("View options");
    expect(wrapper.emitted()).toEqual({});
  });

  it("leaves out an empty summary and the controls when there are none", () => {
    const wrapper = mount(PageHead, { props: { title: "Settings" } });
    expect(wrapper.get("h1").text()).toBe("Settings");
    expect(wrapper.find(".page-head__summary").exists()).toBe(false);
    expect(wrapper.find(".page-head__tools").exists()).toBe(false);
  });
});
