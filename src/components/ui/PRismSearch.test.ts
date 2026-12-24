import { nextTick } from "vue";
import { afterEach, describe, expect, it } from "vitest";
import { mount, type VueWrapper } from "@vue/test-utils";

import PRismSearch from "./PRismSearch.vue";

const mounted: VueWrapper[] = [];

function mountSearch(
  props: Partial<InstanceType<typeof PRismSearch>["$props"]> = {},
  attrs: Record<string, string> = {},
) {
  const wrapper = mount(PRismSearch, {
    props: { modelValue: "", ...props },
    attrs,
    attachTo: document.body,
  });
  mounted.push(wrapper);
  return wrapper;
}

describe("PRismSearch", () => {
  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("renders the magnifier, placeholder and optional hint", () => {
    const wrapper = mountSearch(
      { placeholder: "Search or filter", hint: "/" },
      { "data-search-input": "" },
    );
    const input = wrapper.get("input");
    expect(input.attributes("placeholder")).toBe("Search or filter");
    expect(input.attributes("aria-label")).toBe("Search or filter");
    expect(input.attributes("data-search-input")).toBeDefined();
    expect(wrapper.get("kbd").text()).toBe("/");
    expect(wrapper.find(".search__icon").exists()).toBe(true);
    expect(wrapper.find('button[aria-label="Clear the search"]').exists()).toBe(false);
  });

  it("has no hint when none is given", () => {
    const wrapper = mountSearch({ placeholder: "Find a repository" });
    expect(wrapper.find("kbd").exists()).toBe(false);
    expect(wrapper.find('button[aria-label="Clear the search"]').exists()).toBe(false);
  });

  it("emits what the person types and follows the prop", async () => {
    const wrapper = mountSearch({ modelValue: "repo:web" });
    const input = wrapper.get("input");
    expect((input.element as HTMLInputElement).value).toBe("repo:web");
    await input.setValue("draft");
    expect(wrapper.emitted("update:modelValue")?.[0]).toEqual(["draft"]);
    await wrapper.setProps({ modelValue: "author:ada" });
    expect((input.element as HTMLInputElement).value).toBe("author:ada");
    expect(wrapper.emitted("update:modelValue")).toEqual([["draft"]]);
  });

  it("replaces the hint with a quiet clear button and focuses the field after clearing", async () => {
    const wrapper = mountSearch({ modelValue: "draft", hint: "/" });
    const input = wrapper.get("input");
    expect(wrapper.find("kbd").exists()).toBe(false);
    const clear = wrapper.get('button[aria-label="Clear the search"]');
    expect(clear.classes()).toContain("btn-ghost");
    expect(clear.classes()).toContain("btn-quiet");
    expect(clear.classes()).toContain("btn-sm");
    expect(clear.classes()).toContain("btn-icon");
    expect(clear.get(".icon").classes()).toContain("icon--sm");

    await clear.trigger("click");
    expect(wrapper.emitted("update:modelValue")?.[0]).toEqual([""]);
    expect((input.element as HTMLInputElement).value).toBe("");
    expect(document.activeElement).toBe(input.element);
    expect(wrapper.find('button[aria-label="Clear the search"]').exists()).toBe(false);
    expect(wrapper.find("kbd").exists()).toBe(false);
    (input.element as HTMLInputElement).blur();
    await nextTick();
    expect(wrapper.get("kbd").text()).toBe("/");
  });

  it("exposes focus and blur", () => {
    const wrapper = mountSearch();
    const input = wrapper.get("input");
    wrapper.vm.focus();
    expect(document.activeElement).toBe(input.element);
    wrapper.vm.blur();
    expect(document.activeElement).not.toBe(input.element);
  });

  it("hides the hint while the field has the focus", async () => {
    const wrapper = mountSearch({ hint: "/" });
    const input = wrapper.get("input");
    expect(wrapper.get("kbd").text()).toBe("/");
    (input.element as HTMLInputElement).focus();
    await nextTick();
    expect(wrapper.find("kbd").exists()).toBe(false);
    (input.element as HTMLInputElement).blur();
    await nextTick();
    expect(wrapper.get("kbd").text()).toBe("/");
  });
});
