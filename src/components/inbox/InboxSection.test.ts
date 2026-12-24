import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { Row } from "@/api/types";
import { groupSections } from "@/lib/sections";
import { makeTestAsk, makeTestRow } from "@/lib/testFixtures";
import InboxRow from "./InboxRow.vue";
import InboxSection from "./InboxSection.vue";

const NOW = 2_000_000;
const DAY = 86_400;

function row(id: string, updatedDaysAgo: number, isNew = false): Row {
  return makeTestRow({
    key: { account_id: 1, id },
    title: `Pull request ${id}`,
    section: "waiting",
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

describe("InboxSection", () => {
  it("renders a heading, rows in a list and the column labels", () => {
    const rowsForSection = [row("fresh", 1), row("other", 2)];
    const wrapper = mount(InboxSection, {
      props: {
        group: group(rowsForSection),
        showColumns: true,
        folded: false,
        recentDays: 30,
        now: NOW,
        compact: false,
        openKey: null,
      },
    });
    expect(wrapper.get("h2").text()).toContain("Waiting for review or checks");
    expect(wrapper.get("h2").text()).toContain("2");
    expect(wrapper.find('button[aria-label="About Waiting for review or checks"]').exists()).toBe(
      true,
    );
    expect(wrapper.get(".section__columns").text()).toContain("Threads");
    expect(wrapper.findAll("ul.section__rows > li")).toHaveLength(2);
    expect(wrapper.get(".section__toggle").attributes("aria-expanded")).toBe("true");
  });

  it("folds old rows behind Show, unless they are new", async () => {
    const rowsForSection = [
      row("fresh", 1),
      row("old", 40),
      row("old-new", 45, true),
    ];
    const wrapper = mount(InboxSection, {
      props: {
        group: group(rowsForSection),
        showColumns: false,
        folded: false,
        recentDays: 30,
        now: NOW,
        compact: false,
        openKey: null,
      },
    });
    expect(wrapper.findAll("[data-row-key]").map((item) => item.attributes("data-row-key"))).toEqual([
      "1:fresh",
      "1:old-new",
    ]);
    const older = wrapper.get(".section__older");
    expect(older.text()).toContain("1 more without an update in 30 days.");
    await older.get("button").trigger("click");
    expect(wrapper.findAll("[data-row-key]")).toHaveLength(3);
    expect(wrapper.find(".section__older").exists()).toBe(false);
  });

  it("toggles folding and hides the body when folded", async () => {
    const wrapper = mount(InboxSection, {
      props: {
        group: group([row("fresh", 1)]),
        showColumns: false,
        folded: true,
        recentDays: 30,
        now: NOW,
        compact: false,
        openKey: null,
      },
    });
    expect(wrapper.find("ul.section__rows").exists()).toBe(false);
    expect(wrapper.get(".section__toggle").attributes("aria-expanded")).toBe("false");
    await wrapper.get(".section__toggle").trigger("click");
    expect(wrapper.emitted("toggle")?.[0]).toEqual(["waiting"]);
  });

  it("forwards row events", async () => {
    const item = row("fresh", 1);
    item.asks = [makeTestAsk({ key: "a1", kind: "reply" })];
    const wrapper = mount(InboxSection, {
      props: {
        group: group([item]),
        showColumns: false,
        folded: false,
        recentDays: 30,
        now: NOW,
        compact: false,
        openKey: "1:fresh",
      },
    });
    const rowComponent = wrapper.findComponent(InboxRow);
    expect(rowComponent.props("open")).toBe(true);
    await wrapper.get("[data-row-title]").trigger("click");
    expect(wrapper.emitted("open")?.[0]).toEqual([{ account_id: 1, id: "fresh" }]);
  });
});
