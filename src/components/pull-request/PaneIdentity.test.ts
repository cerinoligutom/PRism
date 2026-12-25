import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { Row } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismLabel from "@/components/ui/PRismLabel.vue";
import PRismStanding from "@/components/ui/PRismStanding.vue";
import PRismState from "@/components/ui/PRismState.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import { makeTestAsk, makeTestPerson, makeTestRow } from "@/lib/testFixtures";
import { DAY, HOUR } from "@/lib/format";
import { stateTip } from "@/lib/tips";
import { tooltipOf } from "@/testing/tooltips";
import PaneIdentity from "./PaneIdentity.vue";

const NOW = 1_000_000;
const PASSED = { state: "passed", total: 12, passed: 12, failed: 0, running: 0 } as const;

function mountIdentity(overrides: Partial<Row> = {}) {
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

  it.each<[string, Partial<Row>, string, string, string | null, readonly string[]]>([
    [
      "open",
      { state: "open", status: "in_review", status_since: NOW - 2 * HOUR },
      "open",
      "Open",
      null,
      ["Ready for review"],
    ],
    [
      "draft",
      { state: "open", status: "draft", status_since: NOW - 2 * DAY },
      "draft",
      "Draft",
      "for 2d",
      [],
    ],
    [
      "queued",
      {
        state: "open",
        status: "queued",
        status_since: NOW - 6 * 60,
        queue: { position: 2, entered_at: NOW - 6 * 60, estimated_seconds: null },
      },
      "queued",
      "Queued",
      null,
      ["2nd in the queue"],
    ],
    [
      "merged",
      { state: "merged", status: "merged", status_since: NOW - 3 * HOUR, closed_at: NOW - 3 * HOUR },
      "merged",
      "Merged",
      "3h ago",
      [],
    ],
    [
      "closed",
      { state: "closed", status: "closed", status_since: NOW - DAY, closed_at: NOW - DAY },
      "closed",
      "Closed",
      "1d ago",
      [],
    ],
  ])(
    "shows the state and what stands beside it for %s",
    (_name, overrides, kind, label, expectedTime, expectedStandings) => {
      const wrapper = mountIdentity(overrides);
      expect(wrapper.getComponent(PRismState).props()).toMatchObject({ kind, look: "label" });
      expect(wrapper.get(".state--label").text()).toBe(label);
      const time = wrapper.find(".detail__time");
      if (expectedTime === null) expect(time.exists()).toBe(false);
      else expect(time.text()).toBe(expectedTime);
      const standings = wrapper.findAllComponents(PRismStanding);
      expect(standings.map((item) => item.props("standing").word)).toEqual(expectedStandings);
      for (const standing of standings) {
        expect(standing.props("size")).toBe("pane");
        expect(standing.props("active")).toBe(true);
      }
    },
  );

  it("shows the time of a draft with its exact time in a tooltip", () => {
    const wrapper = mountIdentity({
      state: "open",
      status: "draft",
      status_since: NOW - 2 * DAY,
    });
    expect(wrapper.get(".detail__time").text()).toBe("for 2d");
    expect(wrapper.findComponent(PRismTooltip).exists()).toBe(true);
  });

  it("explains the state and the lines", () => {
    const wrapper = mountIdentity({ state: "open", status: "draft", additions: 12, deletions: 3 });
    expect(tooltipOf(wrapper, ".state--label")).toMatchObject({
      text: stateTip("draft").text,
      title: undefined,
      disabled: false,
    });
    expect(tooltipOf(wrapper, ".lines")).toMatchObject({
      text: "12 lines added, 3 removed",
      disabled: false,
    });
  });

  it("shows conflicts first and the approval behind them", () => {
    const wrapper = mountIdentity({
      status: "approved",
      status_since: NOW - 3 * HOUR,
      has_conflicts: true,
      base_branch: "main",
      asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
    });
    const standings = wrapper.findAll(".standing");
    expect(standings).toHaveLength(2);
    expect(standings[0]?.classes()).toContain("tone--stop");
    expect(standings[0]?.text()).toContain("Conflicts");
    expect(standings[1]?.classes()).toContain("tone--go");
    expect(standings[1]?.text()).toContain("Approved");
  });

  it("shows conflicts first without an approval", () => {
    const wrapper = mountIdentity({
      status: "in_review",
      status_since: NOW - 5 * HOUR,
      has_conflicts: true,
      base_branch: "main",
      asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
    });
    const standings = wrapper.findAll(".standing");
    expect(standings.map((item) => item.find("span").text())).toEqual([
      "Conflicts",
      "Ready for review",
    ]);
  });

  it("names your own pull request as you with your avatar", () => {
    const wrapper = mountIdentity({ author: makeTestPerson("ada"), is_yours: true });
    expect(wrapper.get(".detail__author").text()).toContain("you");
    expect(wrapper.getComponent(PRismAvatar).props("login")).toBe("you");
  });

  it("names a missing author as a deleted account", () => {
    const wrapper = mountIdentity({ author: null });
    expect(wrapper.get(".detail__author").text()).toContain("A deleted account");
  });

  it("shows the branches, the coloured size and the labels", () => {
    const wrapper = mountIdentity({
      head_branch: "perf/cache-pairs",
      base_branch: "main",
      additions: 1290,
      deletions: 1022,
      changed_files: 12,
      labels: [{ name: "performance", color: "a371f7" }],
    });
    expect(wrapper.get(".detail__branches").text()).toContain("perf/cache-pairs");
    expect(wrapper.get(".detail__branches").text()).toContain("main");
    expect(wrapper.get(".detail__size .lines__added").text()).toBe("+1,290");
    expect(wrapper.get(".detail__size .lines__removed").text()).toBe("-1,022");
    expect(wrapper.findAll(".detail__size .lines__blocks i")).toHaveLength(5);
    expect(wrapper.get(".detail__size").text()).toContain("12 files");
    expect(wrapper.getComponent(PRismLabel).props("name")).toBe("performance");
  });
});
