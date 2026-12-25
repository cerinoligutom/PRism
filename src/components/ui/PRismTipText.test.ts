import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismTipText from "./PRismTipText.vue";

describe("PRismTipText", () => {
  it("shows the title, the text and the note below each other", () => {
    const wrapper = mount(PRismTipText, {
      props: { title: "In review for 4h", text: "Someone has reviewed it.", note: "25 Dec 2026" },
    });
    expect(wrapper.findAll(".tip-text > *").map((part) => part.text())).toEqual([
      "In review for 4h",
      "Someone has reviewed it.",
      "25 Dec 2026",
    ]);
    expect(wrapper.get(".tip-text__title").text()).toBe("In review for 4h");
  });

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

  it("keeps the words apart for screen readers", () => {
    const wrapper = mount(PRismTipText, { props: { title: "Open", text: "It's ready.", note: "Now" } });
    expect(wrapper.element.textContent).toBe("Open It's ready. Now");
  });

  it.each([null, undefined, ""])("leaves out a title and a note of %j", (value) => {
    const wrapper = mount(PRismTipText, { props: { text: "Help", title: value, note: value } });
    expect(wrapper.findAll(".tip-text > *")).toHaveLength(1);
  });
});
