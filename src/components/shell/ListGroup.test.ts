import { defineComponent, h, nextTick } from "vue";
import { mount, type VueWrapper } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Row } from "@/api/types";
import { makeTestRow } from "@/lib/testFixtures";
import { backendMock } from "@/testing/backendMock";

vi.mock("@/api", async () => {
  const { backendMock } = await import("@/testing/backendMock");
  return { backend: backendMock };
});

import ListGroup from "./ListGroup.vue";

const Empty = defineComponent({ render: () => h("div") });
const NOW = 2_000_000;

function makeRow(id: string): Row {
  return makeTestRow({
    key: { account_id: 1, id },
    title: `Pull request ${id}`,
    url: `https://github.com/acme/web/pull/${id}`,
  });
}

const mounted: VueWrapper[] = [];

async function mountGroup(props: {
  rows?: readonly Row[];
  title?: string;
  count?: number;
  fresh?: number;
  explanation?: string;
  folded?: boolean;
  showColumns?: boolean;
  slot?: string;
}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: "/", component: Empty }],
  });
  await router.push("/");
  await router.isReady();
  const wrapper = mount(ListGroup, {
    props: {
      rows: props.rows ?? [makeRow("a"), makeRow("b")],
      now: NOW,
      compact: false,
      openKey: null,
      showColumns: props.showColumns ?? false,
      ...(props.title === undefined ? {} : { title: props.title }),
      ...(props.count === undefined ? {} : { count: props.count }),
      ...(props.fresh === undefined ? {} : { fresh: props.fresh }),
      ...(props.explanation === undefined ? {} : { explanation: props.explanation }),
      ...(props.folded === undefined ? {} : { folded: props.folded }),
    },
    slots: props.slot === undefined ? {} : { default: props.slot },
    global: { plugins: [pinia, router] },
  });
  await nextTick();
  mounted.push(wrapper);
  return wrapper;
}

describe("ListGroup", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    document.body.innerHTML = "";
    backendMock.openUrl.mockResolvedValue(undefined);
  });

  afterEach(() => {
    while (mounted.length > 0) mounted.pop()?.unmount();
    document.body.innerHTML = "";
  });

  it("renders a titled head with count, new count, explanation and columns", async () => {
    const wrapper = await mountGroup({
      title: "Waiting",
      fresh: 2,
      explanation: "Someone else's turn.",
      showColumns: true,
      folded: false,
    });
    const section = wrapper.get("section");
    const heading = wrapper.get("h2");
    expect(section.attributes("data-row-group")).toBeDefined();
    expect(section.attributes("aria-labelledby")).toBe(heading.attributes("id"));
    expect(heading.text()).toContain("Waiting");
    expect(wrapper.get(".list-group__count").text()).toBe("2");
    expect(wrapper.get(".list-group__new").text()).toBe("2 new");
    expect(
      wrapper.find('button[aria-label="About Waiting"]').exists(),
    ).toBe(true);
    expect(wrapper.get(".list-group__columns").text()).toContain("Threads");
    expect(wrapper.get(".list-group__columns").attributes("aria-hidden")).toBe("true");
    const toggle = wrapper.get(".list-group__toggle");
    expect(toggle.attributes("aria-expanded")).toBe("true");
    expect(wrapper.find(`[id="${toggle.attributes("aria-controls")}"]`).exists()).toBe(true);
  });

  it("uses the count prop when given and hides the new label at zero", async () => {
    const wrapper = await mountGroup({
      rows: [makeRow("a"), makeRow("b")],
      title: "Waiting",
      count: 7,
    });
    expect(wrapper.get(".list-group__count").text()).toBe("7");
    expect(wrapper.find(".list-group__new").exists()).toBe(false);
  });

  it("without a title names the first column and labels the section", async () => {
    const wrapper = await mountGroup({ showColumns: true });
    expect(wrapper.find("h2").exists()).toBe(false);
    const placeholder = wrapper.get(".list-group__placeholder");
    expect(placeholder.text()).toBe("Pull request");
    expect(placeholder.attributes("aria-hidden")).toBe("true");
    const section = wrapper.get("section");
    expect(section.attributes("aria-label")).toBe("Pull requests");
    expect(section.attributes("aria-labelledby")).toBeUndefined();
    expect(wrapper.findAll(".list-group__columns span").map((item) => item.text())).toEqual([
      "Threads",
      "Reviewers",
      "Checks",
      "Status",
    ]);
  });

  it("shows no toggle and no chevron when folded is not given", async () => {
    const wrapper = await mountGroup({ title: "acme/web" });
    expect(wrapper.find(".list-group__toggle").exists()).toBe(false);
    expect(wrapper.get(".list-group__title").findAll("svg")).toHaveLength(0);
    expect(wrapper.findAll("[data-row-key]")).toHaveLength(2);
  });

  it("folds with a toggle that emits toggle", async () => {
    const wrapper = await mountGroup({ title: "acme/web", folded: false });
    const toggle = wrapper.get(".list-group__toggle");
    expect(toggle.attributes("aria-expanded")).toBe("true");
    expect(toggle.find("svg").exists()).toBe(true);
    await toggle.trigger("click");
    expect(wrapper.emitted("toggle")).toEqual([[]]);
  });

  it("hides the rows and the slot while folded, and keeps the slot after the rows", async () => {
    const expanded = await mountGroup({
      title: "acme/web",
      folded: false,
      slot: '<p class="extra">Older rows</p>',
    });
    expect(expanded.find("ul.list-rows").exists()).toBe(true);
    expect(expanded.find(".extra").exists()).toBe(true);
    expect(expanded.findAll("ul.list-rows, .extra")[1]?.classes()).toContain("extra");

    const folded = await mountGroup({
      title: "acme/web",
      folded: true,
      slot: '<p class="extra">Older rows</p>',
    });
    expect(folded.find("ul.list-rows").exists()).toBe(false);
    expect(folded.find(".extra").exists()).toBe(false);
    expect(folded.get(".list-group__toggle").attributes("aria-expanded")).toBe("false");
  });

  it("shows the column names only when asked", async () => {
    const shown = await mountGroup({ title: "acme/web", showColumns: true });
    expect(shown.get(".list-group__columns").text()).toContain("Threads");
    const hidden = await mountGroup({ title: "acme/web", showColumns: false });
    expect(hidden.get(".list-group__columns").text()).toBe("");
  });
});
