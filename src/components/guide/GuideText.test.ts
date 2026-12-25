import { defineComponent, h } from "vue";
import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import GuideText from "./GuideText.vue";

function renderText(text: string) {
  const Host = defineComponent({
    setup: () => () => h("span", [h(GuideText, { text })]),
  });
  return mount(Host);
}

describe("GuideText", () => {
  it("renders plain text as one text node", () => {
    const wrapper = renderText("A plain sentence.");
    expect(wrapper.text()).toBe("A plain sentence.");
    expect(wrapper.find("b").exists()).toBe(false);
  });

  it("turns the star markers into bold elements", () => {
    const wrapper = renderText("Someone **mentioned** you, or **replied**.");
    expect(wrapper.text()).toBe("Someone mentioned you, or replied.");
    expect(wrapper.findAll("b").map((item) => item.text())).toEqual(["mentioned", "replied"]);
  });

  it("shows a bold marker at the start of a sentence", () => {
    const wrapper = renderText("**Seen**: it stays.");
    expect(wrapper.get("b").text()).toBe("Seen");
    expect(wrapper.text()).toBe("Seen: it stays.");
  });
});
