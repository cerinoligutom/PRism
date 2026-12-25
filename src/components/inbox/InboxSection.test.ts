import { defineComponent, h, nextTick } from "vue";
import { mount } from "@vue/test-utils";
import { createPinia, setActivePinia } from "pinia";
import { createMemoryHistory, createRouter } from "vue-router";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Row } from "@/api/types";
import SectionIcon from "@/components/ui/SectionIcon.vue";
import { groupSections } from "@/lib/sections";
import { makeTestAsk, makeTestRow } from "@/lib/testFixtures";

const backendMock = vi.hoisted(() => ({
  openUrl: vi.fn(),
  archive: vi.fn(),
  unarchive: vi.fn(),
}));

vi.mock("@/api", () => ({ backend: backendMock }));

import InboxSection from "./InboxSection.vue";

const NOW = 2_000_000;
const DAY = 86_400;
const Empty = defineComponent({ render: () => h("div") });

function row(id: string, updatedDaysAgo: number, isNew = false): Row {
  return makeTestRow({
    key: { account_id: 1, id },
    title: `Pull request ${id}`,
    section: "waiting",
    number: updatedDaysAgo,
    url: `https://github.com/acme/web/pull/${updatedDaysAgo}`,
    updated_at: NOW - updatedDaysAgo * DAY,
    is_new: isNew,
    asks: isNew ? [makeTestAsk({ key: "a1", kind: "reply", is_new: true })] : [],
  });
}

function group(rows: Row[]) {
  const groups = groupSections(rows, [{ section: "waiting", visible: true }]);
  const first = groups[0];
  if (first === undefined) throw new Error("missing group");
  return first;
}

async function mountSection(props: {
  group: ReturnType<typeof group>;
  folded?: boolean;
  openKey?: string | null;
}) {
  const pinia = createPinia();
  setActivePinia(pinia);
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: "/", component: Empty }],
  });
  await router.push("/");
  await router.isReady();
  const wrapper = mount(InboxSection, {
    props: {
      group: props.group,
      folded: props.folded ?? false,
      recentDays: 30,
      now: NOW,
      compact: false,
      openKey: props.openKey ?? null,
    },
    global: { plugins: [pinia, router] },
  });
  await nextTick();
  return { wrapper, router };
}

function settle(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

describe("InboxSection", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    backendMock.openUrl.mockResolvedValue(undefined);
  });

  it("renders a heading, count, rows in a list and no column labels", async () => {
    const { wrapper } = await mountSection({
      group: group([row("fresh", 1), row("other", 2)]),
    });
    expect(wrapper.get("h2").text()).toContain("Waiting for review or checks");
    expect(wrapper.get(".group-head .section-icon")).toBeTruthy();
    expect(wrapper.findComponent(SectionIcon).props("section")).toBe("waiting");
    expect(wrapper.get(".group-head__count").text()).toBe("2");
    expect(
      wrapper.find('button[aria-label="About Waiting for review or checks"]').exists(),
    ).toBe(true);
    expect(wrapper.findAll("ul.list-rows > li")).toHaveLength(2);
    expect(wrapper.get(".group-head__toggle").attributes("aria-expanded")).toBe("true");
  });

  it("does not show the need you or failing sums in the inbox", async () => {
    const failing = makeTestRow({
      key: { account_id: 1, id: "failing" },
      title: "Failing pull request",
      section: "waiting",
      number: 7,
      asks: [makeTestAsk({ key: "a1", kind: "reply" })],
      checks: { state: "failed", total: 4, passed: 2, failed: 2, running: 0 },
    });
    const { wrapper } = await mountSection({ group: group([failing]) });
    expect(wrapper.find(".group-head__you").exists()).toBe(false);
    expect(wrapper.find(".group-head__failing").exists()).toBe(false);
  });

  it("folds old rows behind Show, unless they are new", async () => {
    const { wrapper } = await mountSection({
      group: group([row("fresh", 1), row("old", 40), row("old-new", 45, true)]),
    });
    expect(
      wrapper.findAll("[data-row-key]").map((item) => item.attributes("data-row-key")),
    ).toEqual(["1:fresh", "1:old-new"]);
    const older = wrapper.get(".inbox-section__older");
    expect(older.text()).toContain("1 more without an update in 30 days");
    const show = older.get("button");
    expect(show.classes()).toContain("text-button");
    expect(show.text()).toBe("Show");
    await show.trigger("click");
    expect(wrapper.findAll("[data-row-key]")).toHaveLength(3);
    expect(wrapper.get(".inbox-section__older").text()).toBe("Show fewer");
    await wrapper.get(".inbox-section__older button").trigger("click");
    expect(wrapper.findAll("[data-row-key]")).toHaveLength(2);
    expect(wrapper.get(".inbox-section__older button").text()).toBe("Show");
  });

  it("doesn't say more when all of them are old", async () => {
    const { wrapper } = await mountSection({ group: group([row("old", 40), row("older", 50)]) });
    expect(wrapper.get(".inbox-section__older span").text()).toBe(
      "2 without an update in 30 days",
    );
  });

  it("keeps the button of the older rows, so the focus stays on it", async () => {
    const { wrapper } = await mountSection({ group: group([row("fresh", 1), row("old", 40)]) });
    const button = wrapper.get(".inbox-section__older button");
    await button.trigger("click");
    expect(wrapper.get(".inbox-section__older button").element).toBe(button.element);
  });

  it("toggles folding and hides the body when folded", async () => {
    const { wrapper } = await mountSection({
      group: group([row("fresh", 1)]),
      folded: true,
    });
    expect(wrapper.find("ul.list-rows").exists()).toBe(false);
    expect(wrapper.get(".group-head__toggle").attributes("aria-expanded")).toBe("false");
    await wrapper.get(".group-head__toggle").trigger("click");
    expect(wrapper.emitted("toggle")?.[0]).toEqual(["waiting"]);
  });

  it("opens only the shown rows until Show reveals the old ones", async () => {
    const { wrapper } = await mountSection({
      group: group([row("fresh", 1), row("old", 40)]),
    });
    expect(wrapper.get(".group-head__count").text()).toBe("2");
    await wrapper.get('[data-open-all="github"]').trigger("click");
    await settle();
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://github.com/acme/web/pull/1",
    ]);

    backendMock.openUrl.mockClear();
    await wrapper.get(".inbox-section__older button").trigger("click");
    await wrapper.get('[data-open-all="github"]').trigger("click");
    await settle();
    expect(backendMock.openUrl.mock.calls.map((call) => call[0])).toEqual([
      "https://github.com/acme/web/pull/1",
      "https://github.com/acme/web/pull/40",
    ]);
  });

  it("opens the rows of a folded section", async () => {
    const { wrapper } = await mountSection({
      group: group([row("fresh", 1)]),
      folded: true,
    });
    expect(wrapper.find("ul.list-rows").exists()).toBe(false);
    await wrapper.get('[data-open-all="unravel"]').trigger("click");
    await settle();
    expect(backendMock.openUrl).toHaveBeenCalledWith(
      "https://www.unravel.sh/acme/web/pull/1",
    );
  });

  it("opens the pane when a row title is clicked", async () => {
    const item = row("fresh", 1);
    item.asks = [makeTestAsk({ key: "a1", kind: "reply" })];
    const { wrapper, router } = await mountSection({
      group: group([item]),
      openKey: "1:fresh",
    });
    expect(wrapper.get("article.row").classes()).toContain("row--open");
    await wrapper.get("[data-row-title]").trigger("click");
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(router.currentRoute.value.query.pr).toBe("1:fresh");
  });
});
