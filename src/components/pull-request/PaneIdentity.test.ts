import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import PRismMark from "@/components/ui/PRismMark.vue";
import { makeTestAsk, makeTestRow } from "@/lib/testFixtures";
import { DAY, HOUR } from "@/lib/format";
import PaneIdentity from "./PaneIdentity.vue";

const NOW = 1_000_000;
const PASSED = { state: "passed", total: 12, passed: 12, failed: 0, running: 0 } as const;

function mountIdentity(overrides: Parameters<typeof makeTestRow>[0] = {}) {
  return mount(PaneIdentity, {
    props: {
      row: makeTestRow({ state: "open", status: "approved", status_since: NOW - 2 * HOUR, checks: PASSED, ...overrides }),
      now: NOW,
    },
  });
}

describe("PaneIdentity", () => {
  it("renders code spans in the title", () => {
    const wrapper = mount(PaneIdentity, {
      props: {
        row: makeTestRow({ title: "Fix `parseConfig` for empty files" }),
        now: 1_000_000,
      },
    });
    const title = wrapper.get(".detail__title");
    expect(title.text()).toBe("Fix parseConfig for empty files");
    expect(title.get("code").text()).toBe("parseConfig");
  });

  it("shows one pill with its label, mark and tone", () => {
    const wrapper = mountIdentity();
    const pills = wrapper.findAll(".pill");
    expect(pills).toHaveLength(1);
    expect(pills[0]?.text()).toBe("Approved for 2h");
    expect(pills[0]?.classes()).toContain("pill--go");
    expect(pills[0]?.findComponent(PRismMark).props("kind")).toBe("go");
    expect(wrapper.find(".sr-only").exists()).toBe(false);
  });

  it("shows conflicts first and the approval behind them", () => {
    const wrapper = mountIdentity({
      status: "approved",
      status_since: NOW - 3 * DAY,
      has_conflicts: true,
      base_branch: "main",
      asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
    });
    const pills = wrapper.findAll(".pill");
    expect(pills).toHaveLength(2);
    expect(pills[0]?.text()).toBe("Conflicts with main for 2d");
    expect(pills[0]?.classes()).toContain("pill--stop");
    expect(pills[0]?.findComponent(PRismMark).props("kind")).toBe("conflicts");
    expect(pills[1]?.text()).toContain("Approved for 3d");
    expect(pills[1]?.classes()).toContain("pill--go");
    expect(pills[1]?.findComponent(PRismMark).props("kind")).toBe("almost");
    expect(pills[1]?.get(".sr-only").text()).toBe(", but it conflicts with main");
  });

  it("shows conflicts first without an approval", () => {
    const wrapper = mountIdentity({
      status: "in_review",
      status_since: NOW - 5 * HOUR,
      has_conflicts: true,
      base_branch: "main",
      asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
    });
    const pills = wrapper.findAll(".pill");
    expect(pills.map((pill) => pill.text())).toEqual([
      "Conflicts with main for 2d",
      "Ready for review for 5h",
    ]);
    expect(pills[1]?.classes()).not.toContain("pill--stop");
    expect(pills[1]?.findComponent(PRismMark).props("kind")).toBe("review");
  });

  it.each([
    ["draft", { status: "draft", status_since: NOW - 40 * 60 }, "Draft for 40m", "draft", "pill"],
    [
      "queued",
      {
        status: "queued",
        status_since: NOW - 30 * 60,
        queue: { position: 2, entered_at: NOW - 600, estimated_seconds: null },
      },
      "Queued for 30m",
      "queued",
      "pill--moving",
    ],
  ] as const)("keeps the status first on an open %s with conflicts", (_name, overrides, label, kind, toneClass) => {
    const wrapper = mountIdentity({
      ...overrides,
      has_conflicts: true,
      base_branch: "main",
      asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
    });
    const pills = wrapper.findAll(".pill");
    expect(pills).toHaveLength(2);
    expect(pills[0]?.text()).toBe(label);
    expect(pills[0]?.classes()).toContain(toneClass);
    expect(pills[0]?.findComponent(PRismMark).props("kind")).toBe(kind);
    expect(pills[1]?.text()).toBe("Conflicts with main for 2d");
    expect(pills[1]?.findComponent(PRismMark).props("kind")).toBe("conflicts");
  });

  it("names a missing author as a deleted account", () => {
    const wrapper = mountIdentity({ author: null });
    expect(wrapper.get(".detail__author").text()).toContain("A deleted account");
  });
});
