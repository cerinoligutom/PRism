import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { WorkNumbers, WorkPart, WorkSpan, WorkStats } from "@/api/types";
import PRismLines from "@/components/ui/PRismLines.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { workSpan } from "@/lib/workSpan";
import WorkChart from "./WorkChart.vue";

const NOW = Math.floor(new Date(2026, 11, 24, 12, 0).getTime() / 1000);
const SPAN: WorkSpan = workSpan("month", NOW);

function numbers(overrides: Partial<WorkNumbers> = {}): WorkNumbers {
  return {
    opened: 0,
    merged: 0,
    closed: 0,
    additions: 0,
    deletions: 0,
    merged_after_review: 0,
    merged_first_try: 0,
    merge_seconds: null,
    first_review_seconds: null,
    reviewed: 0,
    approved: 0,
    changes_requested: 0,
    commented: 0,
    code_comments: 0,
    answer_seconds: null,
    ...overrides,
  };
}

function makeStats(parts: readonly WorkPart[], now: Partial<WorkNumbers> = {}): WorkStats {
  return {
    now: numbers(now),
    before: numbers(),
    parts: parts.slice(),
    repositories: [],
    people: [],
    merged: [],
    reviewed: [],
  };
}

function emptyParts(span: WorkSpan): WorkPart[] {
  return span.edges.slice(0, -1).map((from) => ({ from, merged: 0, reviewed: 0 }));
}

describe("WorkChart", () => {
  it("shows the head, bars, top number, running bar and screen reader table", () => {
    const parts = emptyParts(SPAN);
    for (const [index, part] of parts.entries()) {
      if (index === 5 || index === 10) parts[index] = { ...part, merged: 4 };
      if (index === 3) parts[index] = { ...part, merged: 2 };
      if (index === 29) parts[index] = { ...part, merged: 1 };
    }
    const stats = makeStats(parts, {
      opened: 26,
      merged: 11,
      closed: 2,
      additions: 8412,
      deletions: 3105,
    });
    const wrapper = mount(WorkChart, {
      props: { kind: "merged", stats, range: "month", span: SPAN, now: NOW },
    });
    expect(wrapper.get(".stats-chart__head").text()).toContain("Your pull requests merged");
    expect(wrapper.get(".stats-chart__total").text()).toBe("11 in 30 days");
    expect(wrapper.classes()).toContain("tone--merged");
    expect(wrapper.find(".stats-chart__top").text()).toBe("4");
    const slots = wrapper.findAll(".stats-chart__slot");
    expect(slots).toHaveLength(30);
    expect(slots[10]?.find(".stats-chart__top").exists()).toBe(true);
    expect(slots[5]?.find(".stats-chart__top").exists()).toBe(false);
    expect(slots[4]?.find(".stats-chart__bar").exists()).toBe(false);
    expect(slots[29]?.classes()).toContain("stats-chart__slot--running");
    expect(slots[28]?.classes()).not.toContain("stats-chart__slot--running");
    const lines = wrapper.findAll(".stats-chart__line");
    expect(lines).toHaveLength(5);
    expect(lines[0]?.classes()).toContain("stats-chart__line--base");
    const labels = wrapper
      .findAll(".stats-chart__days span")
      .map((label) => label.text())
      .filter((label) => label.length > 0);
    expect(labels).toContain("Today");
    expect(labels).toHaveLength(5);
    expect(wrapper.find(".stats-chart__plot").text()).not.toContain("Nothing");
    const table = wrapper.get("table.sr-only");
    expect(table.findAll("tbody tr")).toHaveLength(30);
    expect(table.findAll("tbody tr")[28]?.text()).toContain("23 Dec");
    expect(table.get("tbody tr").text()).toContain("25 Nov");
    const tooltips = wrapper
      .findAllComponents(PRismTooltip)
      .map((tooltip) => tooltip.props("text"));
    expect(tooltips).toContain("Sat 5 Dec: 4 merged");
    expect(tooltips[29]).toBe("Thu 24 Dec: 1 merged");
  });

  it("draws the facts for merged pull requests", () => {
    const stats = makeStats(emptyParts(SPAN), {
      opened: 26,
      closed: 2,
      additions: 8412,
      deletions: 3105,
    });
    const wrapper = mount(WorkChart, {
      props: { kind: "merged", stats, range: "month", span: SPAN, now: NOW },
    });
    const facts = wrapper.get(".stats-chart__facts");
    expect(facts.text().replace(/\s+/g, " ")).toContain("26 opened");
    expect(facts.text()).toContain("2 closed without merging");
    expect(facts.text()).toContain("in what was merged");
    expect(facts.findComponent(PRismLines).props()).toMatchObject({
      added: 8412,
      removed: 3105,
      active: true,
    });
  });

  it("draws the facts for reviewed pull requests", () => {
    const stats = makeStats(emptyParts(SPAN), {
      reviewed: 41,
      approved: 28,
      changes_requested: 6,
      commented: 7,
      code_comments: 63,
    });
    const wrapper = mount(WorkChart, {
      props: { kind: "reviewed", stats, range: "quarter", span: workSpan("quarter", NOW), now: NOW },
    });
    expect(wrapper.get(".stats-chart__head").text()).toContain("Pull requests you reviewed");
    expect(wrapper.classes()).toContain("tone--review");
    const facts = wrapper.get(".stats-chart__facts");
    expect(facts.text().replace(/\s+/g, " ")).toContain("28 approved");
    expect(facts.text().replace(/\s+/g, " ")).toContain("6 changes requested");
    expect(facts.text().replace(/\s+/g, " ")).toContain("7 commented");
    expect(facts.text().replace(/\s+/g, " ")).toContain("63 comments on code");
    const lastFact = facts.findAll(".stats-chart__fact").at(-1);
    expect(lastFact?.find("svg").exists()).toBe(true);
    expect(lastFact?.classes()).not.toContain("tone--go");
  });

  it("formats the numbers of the lines", () => {
    const parts = emptyParts(SPAN);
    const first = parts[0];
    if (first !== undefined) parts[0] = { ...first, merged: 3000 };
    const stats = makeStats(parts);
    const wrapper = mount(WorkChart, {
      props: { kind: "merged", stats, range: "month", span: SPAN, now: NOW },
    });
    expect(wrapper.findAll(".stats-chart__ticks span").map((tick) => tick.text())).toEqual([
      "0",
      "1,000",
      "2,000",
      "3,000",
    ]);
  });

  it("says there is nothing when everything is 0", () => {
    const stats = makeStats(emptyParts(SPAN));
    const merged = mount(WorkChart, {
      props: { kind: "merged", stats, range: "month", span: SPAN, now: NOW },
    });
    expect(merged.findAll(".stats-chart__line")).toHaveLength(1);
    expect(merged.findAll(".stats-chart__bar")).toHaveLength(0);
    expect(merged.find(".stats-chart__top").exists()).toBe(false);
    expect(merged.get(".stats-chart__nothing").text()).toBe("Nothing merged in this time");
    const reviewed = mount(WorkChart, {
      props: { kind: "reviewed", stats, range: "month", span: SPAN, now: NOW },
    });
    expect(reviewed.get(".stats-chart__nothing").text()).toBe("Nothing reviewed in this time");
  });

  it("uses so far for the last week and keeps slots out of the tab order", () => {
    const span = workSpan("quarter", NOW);
    const parts = emptyParts(span).map((part, index) =>
      index === 12 ? { ...part, reviewed: 3 } : { ...part, reviewed: 0 },
    );
    const stats = makeStats(parts);
    const wrapper = mount(WorkChart, {
      props: { kind: "reviewed", stats, range: "quarter", span, now: NOW },
    });
    const tooltips = wrapper
      .findAllComponents(PRismTooltip)
      .map((tooltip) => tooltip.props("text"));
    expect(tooltips.at(-1)).toBe("18 to 24 Dec so far: 3 reviewed");
    expect(wrapper.findAll(".stats-chart__slot[tabindex]")).toHaveLength(0);
    expect(wrapper.get("table.sr-only tbody tr:last-child").text()).toContain("so far");
  });
});
