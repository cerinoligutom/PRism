import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { CheckCounts, ReviewerState, Row, Stats } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import ReviewersSignal from "@/components/signals/ReviewersSignal.vue";
import { makeTestPerson, makeTestReviewerState, makeTestRow, makeTestWaiting } from "@/lib/testFixtures";
import { DAY, HOUR, WEEK } from "@/lib/format";
import PaneStats from "./PaneStats.vue";

const NOW = 1_000_000;
const NO_CHECKS: CheckCounts = { state: "none", total: 0, passed: 0, failed: 0, running: 0 };

function stats(overrides: Partial<Stats> = {}): Stats {
  return {
    thread_comments: 4,
    general_comments: 2,
    review_summaries: 1,
    bot_comments: 0,
    participants: [makeTestPerson("ada"), makeTestPerson("ben-okafor")],
    reviews: 2,
    approvals: 1,
    change_requests: 0,
    threads: 7,
    threads_resolved: 3,
    oldest_open_thread_at: NOW - 2 * DAY,
    response_seconds: 3 * HOUR,
    first_review_seconds: 19 * HOUR,
    first_review_by: makeTestPerson("ben-okafor"),
    last_comment_at: NOW - HOUR,
    ...overrides,
  };
}

function row(overrides: Partial<Row> = {}): Row {
  return makeTestRow({
    state: "open",
    status: "approved",
    status_since: NOW - 2 * HOUR,
    reviewers: [],
    checks: NO_CHECKS,
    ...overrides,
  });
}

function mountStats(options: { row?: Partial<Row>; stats?: Stats | null } = {}) {
  return mount(PaneStats, {
    props: {
      row: row(options.row),
      stats: options.stats === undefined ? null : options.stats,
      now: NOW,
    },
  });
}

function tileText(wrapper: ReturnType<typeof mountStats>, index: number): string {
  const gate = wrapper.findAll(".gate")[index];
  if (gate === undefined) throw new Error(`no tile ${index}`);
  return (gate.get(".gate__text").text() ?? "").replace(/\s+/g, " ").trim();
}

const reviews = (...states: ReviewerState[]): ReviewerState[] => states;

describe("PaneStats tiles", () => {
  it.each([
    ["nobody was asked", [], "Nobody was asked"],
    ["only bots", reviews(makeTestReviewerState("renovate", "approved", { kind: "bot" })), "Only bots"],
    ["one person wants changes", reviews(makeTestReviewerState("ada", "changes_requested")), "Wants changes"],
    [
      "one of several wants changes",
      reviews(makeTestReviewerState("ada", "changes_requested"), makeTestReviewerState("ben", "pending")),
      "1 wants changes",
    ],
    [
      "two of several want changes",
      reviews(
        makeTestReviewerState("ada", "changes_requested"),
        makeTestReviewerState("ben", "changes_requested"),
        makeTestReviewerState("chi", "pending"),
      ),
      "2 want changes",
    ],
    ["one person approved", reviews(makeTestReviewerState("ada", "approved")), "Approved"],
    [
      "one of several approved",
      reviews(
        makeTestReviewerState("ada", "approved"),
        makeTestReviewerState("ben", "pending"),
        makeTestReviewerState("chi", "pending"),
      ),
      "1 of 3 approved",
    ],
    ["one person commented", reviews(makeTestReviewerState("ada", "commented")), "Commented"],
    [
      "one of several commented",
      reviews(makeTestReviewerState("ada", "commented"), makeTestReviewerState("ben", "pending")),
      "1 of 2 commented",
    ],
    ["one person has not answered", reviews(makeTestReviewerState("ada", "pending")), "Not reviewed"],
    [
      "nobody of several answered",
      reviews(
        makeTestReviewerState("ada", "pending"),
        makeTestReviewerState("ben", "pending"),
        makeTestReviewerState("chi", "pending"),
      ),
      "0 of 3 reviewed",
    ],
    [
      "bots do not count",
      reviews(
        makeTestReviewerState("ada", "approved"),
        makeTestReviewerState("renovate", "changes_requested", { kind: "bot" }),
      ),
      "Approved",
    ],
  ] as const)("writes the reviews tile for %s", (_name, reviewers, expected) => {
    const wrapper = mountStats({ row: { reviewers: [...reviewers] } });
    expect(tileText(wrapper, 1)).toBe(expected);
  });

  it.each([
    ["no checks", NO_CHECKS, [], "No checks"],
    [
      "checks not started",
      NO_CHECKS,
      [makeTestWaiting({ kind: "checks" })],
      "Not started yet",
    ],
    [
      "one passed",
      { state: "passed", total: 1, passed: 1, failed: 0, running: 0 },
      [],
      "The check passed",
    ],
    [
      "all passed",
      { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
      [],
      "All 12 passed",
    ],
    [
      "one failed",
      { state: "failed", total: 1, passed: 0, failed: 1, running: 0 },
      [],
      "The check failed",
    ],
    [
      "some failed",
      { state: "failed", total: 31, passed: 29, failed: 2, running: 0 },
      [],
      "2 of 31 failed",
    ],
    [
      "one running",
      { state: "running", total: 1, passed: 0, failed: 0, running: 1 },
      [],
      "The check is running",
    ],
    [
      "some running",
      { state: "running", total: 14, passed: 8, failed: 0, running: 6 },
      [],
      "8 of 14 finished",
    ],
  ] as const)("writes the checks tile for %s", (_name, checks, waiting, expected) => {
    const wrapper = mountStats({ row: { checks, waiting: [...waiting] } });
    expect(tileText(wrapper, 2)).toBe(expected);
  });

  it("leaves the words readable without a sign and hides them when a sign speaks", () => {
    const empty = mountStats();
    for (const gate of empty.findAll(".gate")) {
      expect(gate.classes()).toContain("gate--none");
      expect(gate.get(".gate__text").attributes("aria-hidden")).toBeUndefined();
      expect(gate.find('[role="img"]').exists()).toBe(false);
    }
    expect(tileText(empty, 0)).toBe("No threads");
    expect(tileText(empty, 1)).toBe("Nobody was asked");
    expect(tileText(empty, 2)).toBe("No checks");

    const signed = mountStats({
      row: {
        threads: { needs_you: 3, open: 2, resolved: 7 },
        reviewers: [makeTestReviewerState("ada", "approved")],
        checks: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
      },
    });
    for (const gate of signed.findAll(".gate")) {
      expect(gate.classes()).not.toContain("gate--none");
      expect(gate.get(".gate__text").attributes("aria-hidden")).toBe("true");
      expect(gate.get('[role="img"]').attributes("aria-label")).toBeTruthy();
    }
  });

  it("leaves the faces without a tooltip of their own", () => {
    const wrapper = mountStats({
      row: {
        reviewers: [
          makeTestReviewerState("ada", "approved"),
          makeTestReviewerState("ben-okafor", "pending"),
        ],
      },
    });
    expect(wrapper.findComponent(ReviewersSignal).props("active")).toBe(false);
    const avatars = wrapper.findAllComponents(PRismAvatar);
    expect(avatars.length).toBeGreaterThan(0);
    expect(avatars.every((avatar) => avatar.props("tooltip") === null)).toBe(true);
  });

  it("draws a bar for threads and checks only when there is something to show", () => {
    const empty = mountStats();
    expect(empty.findAll(".meter")).toHaveLength(0);
    const signed = mountStats({
      row: {
        threads: { needs_you: 3, open: 2, resolved: 7 },
        reviewers: [makeTestReviewerState("ada", "approved")],
        checks: { state: "running", total: 14, passed: 8, failed: 0, running: 6 },
      },
    });
    expect(signed.findAll(".meter")).toHaveLength(2);
    expect(signed.findAll(".meter--pane")).toHaveLength(2);
  });
});

describe("PaneStats durations", () => {
  it("draws no durations when stats are absent or have no values", () => {
    expect(mountStats({ stats: null }).find(".paces").exists()).toBe(false);
    const empty = stats({
      oldest_open_thread_at: null,
      response_seconds: null,
      first_review_seconds: null,
    });
    expect(mountStats({ stats: empty }).find(".paces").exists()).toBe(false);
  });

  it("draws only the durations that have values", () => {
    const one = mountStats({
      stats: stats({ response_seconds: null, first_review_seconds: null }),
    });
    expect(one.findAll(".pace")).toHaveLength(1);
    expect(one.get(".pace__value").text()).toBe("2d");
    expect(one.get(".pace__words").text()).toBe("oldest open thread");

    const two = mountStats({ stats: stats({ first_review_seconds: null }) });
    expect(two.findAll(".pace")).toHaveLength(2);

    const three = mountStats({ stats: stats() });
    expect(three.findAll(".pace")).toHaveLength(3);
    expect(three.findAll(".pace__value").map((cell) => cell.text())).toEqual(["2d", "3h", "19h"]);
    expect(three.findAll(".pace__words").map((cell) => cell.text())).toEqual([
      "oldest open thread",
      "to an answer, median",
      "to the first review",
    ]);
  });

  it("turns the oldest open thread amber just after a week, not just before it", () => {
    const before = mountStats({
      stats: stats({ oldest_open_thread_at: NOW - WEEK + 1 }),
    });
    expect(before.get(".pace__value").classes()).not.toContain("pace__value--old");
    expect(before.find(".pace__clock").exists()).toBe(false);

    const at = mountStats({ stats: stats({ oldest_open_thread_at: NOW - WEEK }) });
    expect(at.get(".pace__value").classes()).toContain("pace__value--old");
    expect(at.find(".pace__clock").exists()).toBe(true);
  });

  it("takes every duration cell as a focus stop for its tooltip", () => {
    const wrapper = mountStats({ stats: stats() });
    for (const cell of wrapper.findAll(".pace")) {
      expect(cell.attributes("tabindex")).toBe("0");
    }
  });
});
