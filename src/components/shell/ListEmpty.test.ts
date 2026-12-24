import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import ListEmpty from "./ListEmpty.vue";

describe("ListEmpty", () => {
  it("shows first sync loading with progress", () => {
    const wrapper = mount(ListEmpty, {
      props: { state: { kind: "loading", progress: { done: 12, total: 30 } } },
    });
    expect(wrapper.get(".empty__title").text()).toBe(
      "Getting your pull requests from GitHub",
    );
    expect(wrapper.text()).toContain("12 of 30");
    const bar = wrapper.get('[role="progressbar"]');
    expect(bar.attributes("aria-valuenow")).toBe("12");
    expect(bar.attributes("aria-valuemax")).toBe("30");
    expect(bar.get("i").attributes("style")).toContain("width: 40%");
  });

  it("shows loading without a bar until there is progress", () => {
    const wrapper = mount(ListEmpty, {
      props: { state: { kind: "loading", progress: null } },
    });
    expect(wrapper.text()).toBe("Getting your pull requests from GitHub");
    expect(wrapper.find('[role="progressbar"]').exists()).toBe(false);
  });

  it("shows the empty inbox copy", () => {
    const wrapper = mount(ListEmpty, { props: { state: { kind: "none" } } });
    expect(wrapper.text()).toContain("No open pull requests");
    expect(wrapper.text()).toContain(
      "The ones you write, review or are mentioned in show up here.",
    );
  });

  it("shows nothing matches and clears the search", async () => {
    const wrapper = mount(ListEmpty, { props: { state: { kind: "search" } } });
    expect(wrapper.text()).toContain("Nothing matches");
    await wrapper.get("button").trigger("click");
    expect(wrapper.emitted("clear-search")).toHaveLength(1);
  });
});
