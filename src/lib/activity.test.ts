import { describe, expect, it } from "vitest";

import type { ActivityItem } from "@/api/types";
import { makeTestAsk } from "@/lib/testFixtures";
import {
  activityDayKey,
  activityEmpty,
  activityItemKey,
  dayLabel,
  filterActivity,
  groupActivity,
  msUntilNextMidnight,
  sortActivity,
} from "./activity";

function item(
  at: number,
  state: ActivityItem["state"],
  accountId = 1,
  key = "ask-1",
  prId = `PR_${key}`,
): ActivityItem {
  return {
    pull_request: { account_id: accountId, id: prId },
    owner: "acme",
    repo: "web",
    number: 12,
    title: "Fix it",
    base_branch: "main",
    ask: makeTestAsk({ key, at }),
    state,
  };
}

function runKeys(items: readonly ActivityItem[]) {
  return groupActivity(items, items[0]?.ask.at ?? 0).flatMap((group) =>
    group.runs.map((run) => run.items.map((entry) => entry.ask.key)),
  );
}

describe("activity days", () => {
  const now = Math.floor(new Date(2025, 11, 23, 12, 0, 0).getTime() / 1000);

  it("names today, yesterday and other days", () => {
    const today = Math.floor(new Date(2025, 11, 23, 8, 0, 0).getTime() / 1000);
    const yesterday = Math.floor(new Date(2025, 11, 22, 8, 0, 0).getTime() / 1000);
    const earlier = Math.floor(new Date(2025, 11, 16, 8, 0, 0).getTime() / 1000);
    const otherYear = Math.floor(new Date(2024, 11, 22, 8, 0, 0).getTime() / 1000);
    expect(dayLabel(today, now)).toBe("Today");
    expect(dayLabel(yesterday, now)).toBe("Yesterday");
    expect(dayLabel(earlier, now)).toBe("Tuesday, 16 December");
    expect(dayLabel(otherYear, now)).toBe("Sunday, 22 December 2024");
  });

  it("sorts and groups by when it happened, newest first", () => {
    const dayOne = now;
    const dayTwo = now - 86_400;
    const items = sortActivity([
      item(dayTwo, "seen"),
      item(dayOne, "new", 1, "a"),
      item(dayOne - 60, "over", 1, "b"),
    ]);
    const groups = groupActivity(items, now);
    expect(groups.map((group) => group.label)).toEqual(["Today", "Yesterday"]);
    expect(groups[0]?.runs.flatMap((run) => run.items.map((entry) => entry.ask.key))).toEqual([
      "a",
      "b",
    ]);
    expect(activityDayKey(dayOne)).toMatch(/^\d{4}-\d{2}-\d{2}$/);
  });

  it("moves to the next day at local midnight", () => {
    const late = new Date(2025, 11, 23, 23, 59, 30, 0).getTime();
    expect(msUntilNextMidnight(late)).toBe(30_000);
  });
});

describe("activity runs", () => {
  const now = Math.floor(new Date(2025, 11, 23, 12, 0, 0).getTime() / 1000);

  it("keeps consecutive entries of one pull request in one run", () => {
    const items = [
      item(now, "new", 1, "a", "PR_1"),
      item(now - 60, "seen", 1, "b", "PR_1"),
    ];
    expect(runKeys(items)).toEqual([["a", "b"]]);
  });

  it("starts a new run when another pull request comes between", () => {
    const items = [
      item(now, "new", 1, "a", "PR_1"),
      item(now - 60, "seen", 1, "b", "PR_2"),
      item(now - 120, "seen", 1, "c", "PR_1"),
    ];
    expect(runKeys(items)).toEqual([["a"], ["b"], ["c"]]);
  });

  it("starts a new run at midnight inside a run", () => {
    const late = Math.floor(new Date(2025, 11, 22, 23, 59, 0).getTime() / 1000);
    const early = Math.floor(new Date(2025, 11, 23, 0, 1, 0).getTime() / 1000);
    const items = [
      item(early, "seen", 1, "a", "PR_1"),
      item(late, "seen", 1, "b", "PR_1"),
    ];
    expect(runKeys(items)).toEqual([["a"], ["b"]]);
    expect(groupActivity(items, now)).toHaveLength(2);
  });

  it("starts a new run for the same pull request in two accounts", () => {
    const items = [
      item(now, "seen", 1, "a", "PR_1"),
      item(now - 60, "seen", 2, "b", "PR_1"),
    ];
    expect(runKeys(items)).toEqual([["a"], ["b"]]);
  });
});

describe("activity filters", () => {
  it("filters by account and leaves out what is over", () => {
    const items = [
      item(10, "new", 1, "a"),
      item(9, "over", 1, "b"),
      item(8, "new", 2, "c"),
    ];
    expect(filterActivity(items, "all", null)).toHaveLength(3);
    expect(filterActivity(items, "needs_you", null).map((entry) => entry.ask.key)).toEqual([
      "a",
      "c",
    ]);
    expect(filterActivity(items, "all", 2).map((entry) => entry.ask.key)).toEqual(["c"]);
    expect(filterActivity(items, "needs_you", 1).map((entry) => entry.ask.key)).toEqual([
      "a",
    ]);
  });

  it("explains an empty list", () => {
    expect(activityEmpty([], [])).toEqual({
      title: "Nothing has needed you yet",
      text: "What people ask of you shows up here, newest first.",
    });
    const over = [item(1, "over")];
    expect(activityEmpty(over, [])).toEqual({ title: "Nothing needs you now" });
    expect(activityEmpty(over, over)).toBeNull();
  });

  it("gives each line a stable key", () => {
    expect(activityItemKey(item(10, "new"))).toBe("1:PR_ask-1:ask-1");
  });
});
