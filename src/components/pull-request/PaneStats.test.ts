import { mount } from "@vue/test-utils";
import { describe, expect, it } from "vitest";

import type { CheckCounts, ReviewerState, Row, Stats } from "@/api/types";
import PRismAvatar from "@/components/ui/PRismAvatar.vue";
import PRismTooltip from "@/components/ui/PRismTooltip.vue";
import ReviewersSignal from "@/components/signals/ReviewersSignal.vue";
import { makeTestPerson, makeTestReviewerState, makeTestRow, makeTestWaiting } from "@/lib/testFixtures";
import { DAY, HOUR, WEEK, formatDay } from "@/lib/format";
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

function statByLabel(wrapper: ReturnType<typeof mountStats>, label: string) {
  const tile = wrapper
    .findAll(".stat")
    .find((item) => item.get(".stat__name").text() === label);
  if (tile === undefined) throw new Error(`no stat ${label}`);
  return tile;
}

const reviews = (...states: ReviewerState[]): ReviewerState[] => states;

describe("PaneStats gates", () => {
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

  it("puts the name and count in the head of each tile and leaves the count out when there is no value", () => {
    const signed = mountStats({
      row: {
        threads: { needs_you: 3, open: 2, resolved: 7 },
        reviewers: [
          makeTestReviewerState("ben-okafor", "changes_requested"),
          makeTestReviewerState("chi", "commented"),
          makeTestReviewerState("farah-h", "pending"),
        ],
        checks: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
      },
    });
    const heads = signed.findAll(".gate__head");
    expect(heads).toHaveLength(3);
    expect(heads[0]?.text()).toBe("Threads7/12");
    expect(heads[0]?.get(".count").classes()).toContain("tone--talk");
    expect(heads[1]?.text()).toBe("Reviewers0/3");
    expect(heads[1]?.get(".count").classes()).toContain("tone--stop");
    expect(heads[2]?.text()).toBe("Checks12/12");
    expect(heads[2]?.get(".count").classes()).toContain("tone--go");

    const empty = mountStats();
    expect(empty.findAll(".gate__head").map((head) => head.text())).toEqual([
      "Threads",
      "Reviewers",
      "Checks",
    ]);
    expect(empty.findAll(".gate__head .count")).toHaveLength(0);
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

  it("leaves the faces without a tooltip or count of their own", () => {
    const wrapper = mountStats({
      row: {
        reviewers: [
          makeTestReviewerState("ada", "approved"),
          makeTestReviewerState("ben-okafor", "pending"),
        ],
      },
    });
    const signal = wrapper.findComponent(ReviewersSignal);
    expect(signal.props("active")).toBe(false);
    expect(signal.props("counted")).toBe(false);
    expect(signal.props("places")).toBe(4);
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

  it("keeps the head inside the tooltip of a tile", () => {
    const wrapper = mountStats({
      row: { threads: { needs_you: 3, open: 2, resolved: 7 } },
    });
    const tooltips = wrapper.findAllComponents(PRismTooltip);
    expect(tooltips.some((tooltip) => tooltip.find(".gate__head").exists())).toBe(true);
  });
});

describe("PaneStats stats", () => {
  it("shows only the age tile while the stats have not loaded", () => {
    const wrapper = mountStats({ stats: null });
    expect(wrapper.get("h3.stats__heading").text()).toBe("Stats");
    const tiles = wrapper.findAll(".stat");
    expect(tiles).toHaveLength(1);
    expect(tiles[0]?.get(".stat__name").text()).toBe("Open for");
    expect(tiles[0]?.attributes("tabindex")).toBe("0");
    const groups = wrapper.findAll(".tiles__group");
    expect(groups).toHaveLength(2);
    expect(groups[0]?.findAll(".stat")).toHaveLength(1);
    expect(groups[0]?.findAll(".stat-placeholder")).toHaveLength(3);
    expect(groups[1]?.findAll(".stat-placeholder")).toHaveLength(4);
    const placeholders = wrapper.findAll(".stat-placeholder");
    expect(placeholders).toHaveLength(7);
    expect(placeholders.every((item) => item.attributes("aria-hidden") === "true")).toBe(true);
  });

  it("shows all eight stats with their colours, values, notes and tooltips", () => {
    const wrapper = mountStats({ stats: stats() });
    const groups = wrapper.findAll(".tiles__group");
    expect(groups).toHaveLength(2);
    expect(groups[0]?.findAll(".stat__name").map((name) => name.text())).toEqual([
      "Open for",
      "First review",
      "Answers take",
      "Oldest thread",
    ]);
    expect(groups[1]?.findAll(".stat__name").map((name) => name.text())).toEqual([
      "Resolved",
      "Comments",
      "Reviews",
      "People",
    ]);
    const tiles = wrapper.findAll(".stat");
    expect(tiles.map((tile) => tile.get(".stat__name").text())).toEqual([
      "Open for",
      "First review",
      "Answers take",
      "Oldest thread",
      "Resolved",
      "Comments",
      "Reviews",
      "People",
    ]);
    expect(tiles.map((tile) => tile.get(".stat__value").element.textContent)).toEqual([
      "2h",
      "19h",
      "3h",
      "2d",
      "42%",
      "7",
      "2",
      "2",
    ]);
    expect(tiles.map((tile) => tile.classes().find((name) => name.startsWith("tone--")))).toEqual([
      "tone--go",
      "tone--review",
      "tone--talk",
      "tone--review",
      "tone--go",
      "tone--talk",
      "tone--review",
      "tone--quiet",
    ]);
    expect(statByLabel(wrapper, "First review").get(".stat__note").text()).toBe("by ben-okafor");
    expect(statByLabel(wrapper, "Answers take").get(".stat__note").text()).toBe(
      "median, in threads",
    );
    expect(statByLabel(wrapper, "Oldest thread").get(".stat__note").text()).toBe(
      `open since ${formatDay(NOW - 2 * DAY, NOW)}`,
    );
    expect(statByLabel(wrapper, "Resolved").get(".stat__note").text()).toBe("3 of 7 threads");
    expect(statByLabel(wrapper, "Comments").get(".stat__note").text()).toBe(
      "4 in threads, 3 beside",
    );
    expect(statByLabel(wrapper, "People").get(".stat__note").text()).toBe("last active 1h ago");
    expect(statByLabel(wrapper, "Comments").text()).toContain("Comments");
    expect(statByLabel(wrapper, "Comments").text()).toContain("4 in threads, 3 beside");
    for (const tile of tiles) expect(tile.attributes("tabindex")).toBe("0");
    const tooltipTexts = wrapper.findAllComponents(PRismTooltip).map((item) => item.props("text"));
    expect(tooltipTexts).toContain("Half of the answers in threads came faster");
    expect(tooltipTexts).toContain("1 approved, 1 commented");
    expect(tooltipTexts).toContain("3 of 7 threads are resolved");
    expect(statByLabel(wrapper, "Reviews").classes()).toContain("stat--verdicts");
    expect(statByLabel(wrapper, "Comments").classes()).not.toContain("stat--verdicts");
  });

  it("shows signs for the review verdicts and never a zero", () => {
    const wrapper = mountStats({
      stats: stats({ reviews: 2, approvals: 0, change_requests: 0 }),
    });
    const tile = statByLabel(wrapper, "Reviews");
    expect(tile.find(".verdict--approved").exists()).toBe(false);
    expect(tile.find(".verdict--changes").exists()).toBe(false);
    expect(tile.get(".verdict--commented").text()).toBe("2");
    expect(tile.get(".stat__note").text()).not.toContain("0");
    expect(tile.get(".sr-only").text()).toBe("2 commented");

    const none = mountStats({
      stats: stats({ reviews: 0, approvals: 0, change_requests: 0 }),
    });
    const empty = statByLabel(none, "Reviews");
    expect(empty.findAll(".verdict")).toHaveLength(0);
    expect(empty.get(".stat__note").text()).not.toContain("0");
  });

  it("shows all three verdict signs when each has a number", () => {
    const wrapper = mountStats({
      stats: stats({ reviews: 4, approvals: 2, change_requests: 1 }),
    });
    const tile = statByLabel(wrapper, "Reviews");
    expect(tile.get(".verdict--approved").text()).toBe("2");
    expect(tile.get(".verdict--changes").text()).toBe("1");
    expect(tile.get(".verdict--commented").text()).toBe("1");
    expect(tile.get(".sr-only").text()).toBe("2 approved, 1 requested changes, 1 commented");
  });

  it("turns the oldest open thread old only from a week on", () => {
    const before = mountStats({ stats: stats({ oldest_open_thread_at: NOW - WEEK + 1 }) });
    expect(statByLabel(before, "Oldest thread").get(".stat__value").classes()).not.toContain(
      "stat__value--old",
    );
    const at = mountStats({ stats: stats({ oldest_open_thread_at: NOW - WEEK }) });
    expect(statByLabel(at, "Oldest thread").get(".stat__value").classes()).toContain(
      "stat__value--old",
    );
  });

  it("leaves tiles out when they have no value and keeps the first review with a dash", () => {
    const wrapper = mountStats({
      stats: stats({
        response_seconds: null,
        oldest_open_thread_at: null,
        first_review_seconds: null,
        first_review_by: null,
        threads: 0,
        threads_resolved: 0,
      }),
    });
    expect(wrapper.findAll(".stat__name").map((name) => name.text())).toEqual([
      "Open for",
      "First review",
      "Comments",
      "Reviews",
      "People",
    ]);
    const first = statByLabel(wrapper, "First review");
    expect(first.get(".stat__value").element.textContent).toBe("-");
    expect(first.get(".stat__note").text()).toBe("nobody has reviewed it");
  });
});
