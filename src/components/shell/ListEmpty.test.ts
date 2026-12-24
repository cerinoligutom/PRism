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
    expect(bar.classes()).toContain("empty__bar");
    expect(bar.get("i").classes()).toContain("progress__bar--accent");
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

  it("says nothing needs you and points at the lists", () => {
    const wrapper = mount(ListEmpty, { props: { state: { kind: "other-lists" } } });
    expect(wrapper.get(".empty__title").text()).toBe("Nothing needs you right now");
    expect(wrapper.get(".empty__text").text()).toBe(
      "Your other pull requests are in the lists on the left.",
    );
  });

  it("describes an empty archive with the configured retention", () => {
    const withDays = mount(ListEmpty, {
      props: { state: { kind: "archive", afterDays: 30 } },
    });
    expect(withDays.get(".empty__title").text()).toBe("The archive is empty");
    expect(withDays.get(".empty__text").text()).toBe(
      "Pull requests that were merged or closed move here after 30 days without an update.",
    );
    const oneDay = mount(ListEmpty, {
      props: { state: { kind: "archive", afterDays: 1 } },
    });
    expect(oneDay.get(".empty__text").text()).toBe(
      "Pull requests that were merged or closed move here after 1 day without an update.",
    );
    const off = mount(ListEmpty, {
      props: { state: { kind: "archive", afterDays: 0 } },
    });
    expect(off.get(".empty__text").text()).toBe("Pull requests you archive show up here.");
  });

  it("shows nothing matches and clears the search", async () => {
    const wrapper = mount(ListEmpty, { props: { state: { kind: "search" } } });
    expect(wrapper.text()).toContain("Nothing matches");
    await wrapper.get("button").trigger("click");
    expect(wrapper.emitted("clear-search")).toHaveLength(1);
  });
});
