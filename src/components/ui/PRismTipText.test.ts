import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismTipText from "./PRismTipText.vue";

describe("PRismTipText", () => {
  it("shows the main line and a quiet second line", () => {
    const wrapper = mount(PRismTipText, {
      props: { text: "24 Dec 2026, 9:00 am", note: "More than a week ago" },
    });
    expect(wrapper.get(".tip-text__text").text()).toBe("24 Dec 2026, 9:00 am");
    expect(wrapper.get(".tip-text__note").text()).toBe("More than a week ago");
  });

  it("leaves out the second line without a note", () => {
    const wrapper = mount(PRismTipText, { props: { text: "Just a line" } });
    expect(wrapper.text()).toBe("Just a line");
    expect(wrapper.find(".tip-text__note").exists()).toBe(false);
  });
});
