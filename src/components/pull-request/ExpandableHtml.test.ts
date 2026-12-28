import { nextTick } from "vue";
import { flushPromises, mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import ExpandableHtml from "./ExpandableHtml.vue";

describe("ExpandableHtml", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockImplementation(function (
      this: HTMLElement,
    ) {
      return this.classList.contains("expandable__content") ? 600 : 0;
    });
  });

  afterEach(() => {
    document.documentElement.style.removeProperty("font-size");
    vi.restoreAllMocks();
  });

  it("clamps a tall comment and folds it back with Show less", async () => {
    const wrapper = mount(ExpandableHtml, {
      props: { html: "<p>Long comment</p>" },
    });
    await flushPromises();
    await nextTick();
    await nextTick();
    const content = wrapper.get(".expandable__content");
    expect(content.classes()).toContain("expandable__content--clamped");
    const showAll = wrapper.get(".text-button");
    expect(showAll.text()).toBe("Show all");
    expect(showAll.attributes("aria-expanded")).toBe("false");

    await showAll.trigger("click");
    expect(content.classes()).not.toContain("expandable__content--clamped");
    const showLess = wrapper.get(".text-button");
    expect(showLess.text()).toBe("Show less");
    expect(showLess.attributes("aria-expanded")).toBe("true");

    await showLess.trigger("click");
    expect(content.classes()).toContain("expandable__content--clamped");
    expect(wrapper.get(".text-button").text()).toBe("Show all");
  });

  it("shows no control when the comment is short or clamping is off", async () => {
    vi.restoreAllMocks();
    vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(100);
    const short = mount(ExpandableHtml, { props: { html: "<p>Short</p>" } });
    await flushPromises();
    await nextTick();
    await nextTick();
    expect(short.find(".text-button").exists()).toBe(false);

    vi.restoreAllMocks();
    vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(600);
    const unclamped = mount(ExpandableHtml, {
      props: { html: "<p>Long</p>", clamp: false },
    });
    await flushPromises();
    await nextTick();
    await nextTick();
    expect(unclamped.find(".text-button").exists()).toBe(false);
  });

  it("brings a tall comment back into view when it folds", async () => {
    const wrapper = mount(ExpandableHtml, {
      props: { html: "<p>Long comment</p>" },
    });
    await flushPromises();
    await nextTick();
    await nextTick();
    const scrollIntoView = vi.spyOn(
      wrapper.get(".expandable__content").element,
      "scrollIntoView",
    );

    await wrapper.get(".text-button").trigger("click");
    await flushPromises();
    expect(scrollIntoView).not.toHaveBeenCalled();

    await wrapper.get(".text-button").trigger("click");
    await flushPromises();
    expect(scrollIntoView).toHaveBeenCalledExactlyOnceWith({ block: "nearest" });
  });

  it("doesn't cut a comment of 380 real pixels at Extra large but does at Default", async () => {
    vi.restoreAllMocks();
    vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(380);

    document.documentElement.style.fontSize = "20px";
    const large = mount(ExpandableHtml, { props: { html: "<p>Long comment</p>" } });
    await flushPromises();
    await nextTick();
    await nextTick();
    expect(large.find(".text-button").exists()).toBe(false);

    document.documentElement.style.fontSize = "16px";
    const normal = mount(ExpandableHtml, { props: { html: "<p>Long comment</p>" } });
    await flushPromises();
    await nextTick();
    await nextTick();
    expect(normal.find(".text-button").exists()).toBe(true);
  });
});
