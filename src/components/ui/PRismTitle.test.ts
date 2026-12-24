import { mount } from "@vue/test-utils";
import { defineComponent } from "vue";
import { describe, expect, it } from "vitest";

import PRismTitle from "./PRismTitle.vue";

function mountInDiv(title: string) {
  const Host = defineComponent({
    components: { PRismTitle },
    setup: () => ({ title }),
    template: `<div><PRismTitle :title="title" /></div>`,
  });
  return mount(Host);
}

describe("PRismTitle", () => {
  it("renders plain text without a wrapper", () => {
    const wrapper = mount(PRismTitle, { props: { title: "Fix the cache" } });
    expect(wrapper.text()).toBe("Fix the cache");
    expect(wrapper.find("div, span, p").exists()).toBe(false);
  });

  it("renders code spans and leaves no space between parts", () => {
    const wrapper = mountInDiv("a`parseConfig`b");
    expect(wrapper.get("div").text()).toBe("aparseConfigb");
    const code = wrapper.get("code");
    expect(code.text()).toBe("parseConfig");
    expect(code.classes()).toContain("title__code");
    expect(wrapper.findAll("code")).toHaveLength(1);
  });

  it("renders two code spans and the text between them", () => {
    const wrapper = mountInDiv("Fix `a` and `b`");
    expect(wrapper.get("div").text()).toBe("Fix a and b");
    expect(wrapper.findAll("code").map((item) => item.text())).toEqual(["a", "b"]);
  });

  it("renders an empty title as nothing", () => {
    const wrapper = mount(PRismTitle, { props: { title: "" } });
    expect(wrapper.text()).toBe("");
    expect(wrapper.find("code").exists()).toBe(false);
  });
});
