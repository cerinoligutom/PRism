import { mount } from "@vue/test-utils";
import { createMemoryHistory, createRouter } from "vue-router";
import { describe, expect, it } from "vitest";

import type { EmptyList } from "./ListEmpty.vue";
import ListEmpty from "./ListEmpty.vue";

async function mountNone(list: EmptyList) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: "/", component: { template: "<div />" } },
      { path: "/settings/repositories", component: { template: "<div />" } },
    ],
  });
  await router.push("/");
  await router.isReady();
  return mount(ListEmpty, {
    props: { state: { kind: "none", list } },
    global: { plugins: [router] },
  });
}

const NONE_TEXTS: readonly [EmptyList, string][] = [
  ["inbox", "The ones you write, review or are mentioned in show up here."],
  ["authored", "The ones you write show up here."],
  ["review_requested", "The ones you or your teams are asked to review show up here."],
  ["assigned", "The ones assigned to you show up here."],
  ["involved", "The ones you write, review or are mentioned in show up here."],
  ["tracked", "The open ones of the repositories you track show up here."],
  ["all", "The ones you write, review or are mentioned in show up here."],
  ["view", "The ones that fit this view show up here."],
];

describe("ListEmpty", () => {
  it("shows first sync loading with progress", () => {
    const wrapper = mount(ListEmpty, {
      props: { state: { kind: "loading", progress: { done: 12, total: 30 } } },
    });
    expect(wrapper.get(".empty__title").text()).toBe(
      "Getting your pull requests from GitHub",
    );
    expect(wrapper.get(".empty__progress-text").text()).toBe("12 of 30 pull requests");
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

  it.each(NONE_TEXTS)("explains an empty %s list", async (list, text) => {
    const wrapper = await mountNone(list);
    expect(wrapper.get(".empty__title").text()).toBe("No open pull requests");
    expect(wrapper.get(".empty__text").text()).toBe(text);
  });

  it("offers to choose repositories when Tracked is empty", async () => {
    const wrapper = await mountNone("tracked");
    const link = wrapper.get("a");
    expect(link.text()).toBe("Choose repositories");
    expect(link.attributes("href")).toBe("/settings/repositories");
    expect(wrapper.findAll("button")).toHaveLength(0);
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
    expect(wrapper.get(".empty__title").text()).toBe("Nothing matches");
    expect(wrapper.find(".empty__text").exists()).toBe(false);
    await wrapper.get("button").trigger("click");
    expect(wrapper.emitted("clear-search")).toHaveLength(1);
  });

  it("says how many match in the lists when the inbox has none", async () => {
    const wrapper = mount(ListEmpty, { props: { state: { kind: "search", inLists: 3 } } });
    expect(wrapper.get(".empty__title").text()).toBe("Nothing in the inbox matches");
    expect(wrapper.get(".empty__text").text()).toBe(
      "3 pull requests in the lists on the left do.",
    );
    await wrapper.get("button").trigger("click");
    expect(wrapper.emitted("clear-search")).toHaveLength(1);
  });
});
