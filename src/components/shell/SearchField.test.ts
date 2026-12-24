import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import SearchField from "./SearchField.vue";

describe("SearchField", () => {
  it("renders the search icon, placeholder and slash hint", () => {
    const wrapper = mount(SearchField, { props: { modelValue: "" } });
    const input = wrapper.get("input");
    expect(input.attributes("placeholder")).toBe("Search or filter");
    expect(input.attributes("aria-label")).toBe("Search or filter");
    expect(input.attributes("data-search-input")).toBeDefined();
    expect(wrapper.get("kbd").text()).toBe("/");
    expect(wrapper.find("svg").exists()).toBe(true);
  });

  it("emits what the person types and follows the prop", async () => {
    const wrapper = mount(SearchField, { props: { modelValue: "repo:web" } });
    const input = wrapper.get("input");
    expect((input.element as HTMLInputElement).value).toBe("repo:web");
    await input.setValue("repo:web is:draft");
    expect(wrapper.emitted("update:modelValue")?.[0]).toEqual(["repo:web is:draft"]);
    await wrapper.setProps({ modelValue: "author:ada" });
    expect((input.element as HTMLInputElement).value).toBe("author:ada");
  });

  it("leaves the field on Escape", async () => {
    const wrapper = mount(SearchField, {
      props: { modelValue: "" },
      attachTo: document.body,
    });
    const input = wrapper.get("input");
    (input.element as HTMLInputElement).focus();
    expect(document.activeElement).toBe(input.element);
    await input.trigger("keydown", { key: "Escape" });
    expect(document.activeElement).not.toBe(input.element);
    wrapper.unmount();
  });

  it("shows the clear button once there is text and puts the focus back in the field", async () => {
    const wrapper = mount(SearchField, {
      props: { modelValue: "draft" },
      attachTo: document.body,
    });
    const input = wrapper.get("input");
    expect(wrapper.find("kbd").exists()).toBe(false);
    const clear = wrapper.get('button[aria-label="Clear the search"]');
    await clear.trigger("click");
    expect(wrapper.emitted("update:modelValue")?.[0]).toEqual([""]);
    expect(document.activeElement).toBe(input.element);
    expect(wrapper.find("kbd").exists()).toBe(false);
    await input.trigger("blur");
    expect(wrapper.get("kbd").text()).toBe("/");
    wrapper.unmount();
  });
});
