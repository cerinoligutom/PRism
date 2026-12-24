import { defineComponent, h, nextTick } from "vue";
import { mount, type VueWrapper } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { Row, Section } from "@/api/types";
import PRismCheckSign from "@/components/ui/PRismCheckSign.vue";
import SectionIcon from "@/components/ui/SectionIcon.vue";
import { makeTestAsk, makeTestRow } from "@/lib/testFixtures";
import { backendMock } from "@/testing/backendMock";

vi.mock("@/api", async () => {
  const { backendMock } = await import("@/testing/backendMock");
  return { backend: backendMock };
});

import ListGroup from "./ListGroup.vue";

const Empty = defineComponent({ render: () => h("div") });
const NOW = 2_000_000;

function makeRow(id: string, overrides: Partial<Row> = {}): Row {
  return makeTestRow({
    key: { account_id: 1, id },
    title: `Pull request ${id}`,
    url: `https://github.com/acme/web/pull/${id}`,
    ...overrides,
  });
}

const passedChecks: Row["checks"] = { state: "passed", total: 2, passed: 2, failed: 0, running: 0 };
const failedChecks: Row["checks"] = { state: "failed", total: 2, passed: 1, failed: 1, running: 0 };
const noChecks: Row["checks"] = { state: "none", total: 0, passed: 0, failed: 0, running: 0 };

const mounted: VueWrapper[] = [];

async function mountGroup(props: {
  rows?: readonly Row[];
  title?: string;
  count?: number;
  fresh?: number;
  explanation?: string;
  folded?: boolean;
  archived?: boolean;
  sums?: boolean;
  section?: Section;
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
      ...(props.title === undefined ? {} : { title: props.title }),
      ...(props.count === undefined ? {} : { count: props.count }),
      ...(props.fresh === undefined ? {} : { fresh: props.fresh }),
      ...(props.explanation === undefined ? {} : { explanation: props.explanation }),
      ...(props.folded === undefined ? {} : { folded: props.folded }),
      ...(props.archived === undefined ? {} : { archived: props.archived }),
      ...(props.sums === undefined ? {} : { sums: props.sums }),
      ...(props.section === undefined ? {} : { section: props.section }),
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

  it("renders a titled head with count, new count, explanation and open all", async () => {
    const wrapper = await mountGroup({
      title: "Waiting",
      fresh: 2,
      explanation: "Someone else's turn.",
      folded: false,
    });
    const section = wrapper.get("section");
    const heading = wrapper.get("h2");
    expect(section.attributes("data-row-group")).toBeDefined();
    expect(section.attributes("aria-labelledby")).toBe(heading.attributes("id"));
    expect(heading.text()).toContain("Waiting");
    expect(wrapper.get(".group-head__count").text()).toBe("2");
    expect(wrapper.get(".group-head__new").text()).toBe("2 new");
    expect(wrapper.find(".group-head__dot").exists()).toBe(true);
    expect(
      wrapper.find('button[aria-label="About Waiting"]').exists(),
    ).toBe(true);
    expect(wrapper.findAll("[data-open-all]")).toHaveLength(2);
    const toggle = wrapper.get(".group-head__toggle");
    expect(toggle.attributes("aria-expanded")).toBe("true");
    expect(wrapper.find(`[id="${toggle.attributes("aria-controls")}"]`).exists()).toBe(true);
  });

  it("uses the count prop when given and hides the new label at zero", async () => {
    const wrapper = await mountGroup({
      rows: [makeRow("a"), makeRow("b")],
      title: "Waiting",
      count: 7,
    });
    expect(wrapper.get(".group-head__count").text()).toBe("7");
    expect(wrapper.find(".group-head__new").exists()).toBe(false);
  });

  it("counts new rows when no fresh prop is given", async () => {
    const wrapper = await mountGroup({
      rows: [makeRow("a", { is_new: true }), makeRow("b", { is_new: false })],
      title: "acme/web",
    });
    expect(wrapper.get(".group-head__new").text()).toBe("1 new");
  });

  it("gives a list without groups the title Pull requests and folds nothing", async () => {
    const wrapper = await mountGroup({});
    expect(wrapper.get("h2").text()).toBe("Pull requests");
    const section = wrapper.get("section");
    expect(section.attributes("aria-labelledby")).toBe(wrapper.get("h2").attributes("id"));
    expect(wrapper.find(".group-head__toggle").exists()).toBe(false);
    expect(wrapper.get(".group-head__title").findAll("svg")).toHaveLength(0);
    expect(wrapper.findAll("[data-row-key]")).toHaveLength(2);
  });

  it("shows a section icon only when it has a section", async () => {
    const withSection = await mountGroup({
      title: "Waiting",
      folded: false,
      section: "waiting",
    });
    expect(withSection.findComponent(SectionIcon).props("section")).toBe("waiting");
    const withoutSection = await mountGroup({ title: "acme/web" });
    expect(withoutSection.findComponent(SectionIcon).exists()).toBe(false);
  });

  it("shows the need you and failing sums only when they are not zero", async () => {
    const rows = [
      makeRow("one", {
        asks: [makeTestAsk({ key: "a1", kind: "reply" })],
        checks: failedChecks,
        status: "draft",
      }),
      makeRow("two", {
        asks: [makeTestAsk({ key: "a2", kind: "reply" })],
        checks: passedChecks,
      }),
      makeRow("three", { checks: failedChecks }),
      makeRow("four", { checks: noChecks }),
    ];
    const wrapper = await mountGroup({ title: "acme/web", rows });
    expect(wrapper.get(".group-head__you").text()).toBe("2 need you");
    expect(wrapper.get(".group-head__you").find(".group-head__block").exists()).toBe(true);
    expect(wrapper.get(".group-head__failing").text()).toBe("2 failing");
    const sign = wrapper.get(".group-head__failing").findComponent(PRismCheckSign);
    expect(sign.props("state")).toBe("failed");
    expect(sign.props("size")).toBe(12);

    const singular = await mountGroup({
      title: "acme/web",
      rows: [
        makeRow("one", {
          asks: [makeTestAsk({ key: "a1", kind: "reply" })],
          checks: failedChecks,
        }),
      ],
    });
    expect(singular.get(".group-head__you").text()).toBe("1 needs you");
    expect(singular.get(".group-head__failing").text()).toBe("1 failing");

    const none = await mountGroup({
      title: "acme/web",
      rows: [makeRow("one", { asks: [], checks: noChecks })],
    });
    expect(none.find(".group-head__you").exists()).toBe(false);
    expect(none.find(".group-head__failing").exists()).toBe(false);
  });

  it("hides the sums when asked, as in the inbox", async () => {
    const wrapper = await mountGroup({
      title: "Waiting",
      sums: false,
      rows: [
        makeRow("one", {
          asks: [makeTestAsk({ key: "a1", kind: "reply" })],
          checks: failedChecks,
        }),
      ],
    });
    expect(wrapper.find(".group-head__you").exists()).toBe(false);
    expect(wrapper.find(".group-head__failing").exists()).toBe(false);
  });

  it("shows no sums in the archive, where nothing needs anyone", async () => {
    const wrapper = await mountGroup({
      archived: true,
      rows: [
        makeRow("one", {
          asks: [makeTestAsk({ key: "a1", kind: "reply" })],
          checks: failedChecks,
        }),
      ],
    });
    expect(wrapper.find(".group-head__you").exists()).toBe(false);
    expect(wrapper.find(".group-head__failing").exists()).toBe(false);
  });

  it("shows no toggle and no chevron when folded is not given", async () => {
    const wrapper = await mountGroup({ title: "acme/web" });
    expect(wrapper.find(".group-head__toggle").exists()).toBe(false);
    expect(wrapper.get(".group-head__title").findAll("svg")).toHaveLength(0);
    expect(wrapper.findAll("[data-row-key]")).toHaveLength(2);
  });

  it("folds with a toggle that emits toggle", async () => {
    const wrapper = await mountGroup({ title: "acme/web", folded: false });
    const toggle = wrapper.get(".group-head__toggle");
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
      fresh: 1,
      slot: '<p class="extra">Older rows</p>',
    });
    expect(folded.find("ul.list-rows").exists()).toBe(false);
    expect(folded.find(".extra").exists()).toBe(false);
    expect(folded.get(".group-head__new").text()).toBe("1 new");
    expect(folded.get(".group-head__toggle").attributes("aria-expanded")).toBe("false");
  });

  it("folds from its title, and not from the info button or Open all", async () => {
    const wrapper = await mountGroup({
      title: "acme/web",
      folded: false,
      explanation: "Why this group.",
    });
    const emitted = () => wrapper.emitted("toggle")?.length ?? 0;
    await wrapper.get(".group-head__toggle").trigger("click");
    expect(emitted()).toBe(1);

    await wrapper.get('button[aria-label="About acme/web"]').trigger("click");
    await wrapper.get('[data-open-all="github"]').trigger("click");
    expect(emitted()).toBe(1);
  });
});
