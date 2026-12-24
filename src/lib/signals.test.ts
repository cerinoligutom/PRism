import { describe, expect, it } from "vitest";

import type { CheckCounts, ReviewerState, Row } from "@/api/types";
import { segmentsText } from "./asks";
import { DAY, HOUR, WEEK } from "./format";
import {
  approvalsCount,
  checkParts,
  checksCount,
  checksLabel,
  checksStarting,
  checksWords,
  isOld,
  orderReviewers,
  paneStandings,
  reviewerSentence,
  reviewersLabel,
  reviewsWords,
  standing,
  standings,
  standingText,
  stateKind,
  stateTime,
  threadsCount,
  threadsLabel,
  threadsLength,
  threadParts,
  waitingText,
  type Count,
  type Standing,
} from "./signals";
import { makeTestAsk, makeTestPerson, makeTestReviewerState, makeTestRow, makeTestWaiting } from "./testFixtures";

const NOW = 1_000_000;

const CHECKS = {
  none: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
  starting: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
  running: { state: "running", total: 14, passed: 8, failed: 0, running: 6 },
  runningOne: { state: "running", total: 1, passed: 0, failed: 0, running: 1 },
  failed: { state: "failed", total: 31, passed: 29, failed: 2, running: 0 },
  failedOne: { state: "failed", total: 1, passed: 0, failed: 1, running: 0 },
  failedRunningOne: { state: "failed", total: 31, passed: 24, failed: 2, running: 5 },
  failedStillOne: { state: "failed", total: 3, passed: 1, failed: 1, running: 1 },
  passed: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
  passedOne: { state: "passed", total: 1, passed: 1, failed: 0, running: 0 },
} satisfies Record<string, CheckCounts>;

describe("standing", () => {
  it.each([
    [
      "merged",
      { state: "merged", status: "merged", status_since: NOW - 5 * DAY },
      { kind: "merged", mark: "merged", word: "Merged", tone: "merged", at: NOW - 5 * DAY, label: "Merged 5d ago", gap: null },
    ],
    [
      "closed",
      { state: "closed", status: "closed", status_since: NOW - 3 * DAY },
      { kind: "closed", mark: "closed", word: "Closed", tone: "stop", at: NOW - 3 * DAY, label: "Closed 3d ago", gap: null },
    ],
    [
      "queued",
      {
        state: "open",
        status: "queued",
        status_since: NOW - 30 * 60,
        queue: { position: 2, entered_at: NOW - 600, estimated_seconds: null },
      },
      { kind: "queued", mark: "queued", word: "Queued, 2nd", tone: "moving", at: NOW - 1800, label: "Queued for 30m", gap: null },
    ],
    [
      "queued without a position",
      { state: "open", status: "queued", status_since: NOW - 30 * 60, queue: null },
      { kind: "queued", mark: "queued", word: "Queued", tone: "moving", at: NOW - 1800, label: "Queued for 30m", gap: null },
    ],
    [
      "draft",
      { state: "open", status: "draft", status_since: NOW - 40 * 60 },
      { kind: "draft", mark: "draft", word: "Draft", tone: "quiet", at: NOW - 2400, label: "Draft for 40m", gap: null },
    ],
    [
      "changes requested",
      { state: "open", status: "changes_requested", status_since: NOW - 4 * HOUR },
      {
        kind: "changes_requested",
        mark: "stop",
        word: "Changes requested",
        tone: "stop",
        at: NOW - 4 * HOUR,
        label: "Changes requested for 4h",
        gap: null,
      },
    ],
    [
      "ready while in review uses the ask's time",
      {
        state: "open",
        status: "in_review",
        status_since: NOW - 5 * HOUR,
        asks: [makeTestAsk({ kind: "ready", at: NOW - 20 * 60 })],
      },
      { kind: "ready_to_merge", mark: "go", word: "Ready to merge", tone: "go", at: NOW - 1200, label: "Ready to merge for 20m", gap: null },
    ],
    [
      "approved with nothing missing",
      {
        state: "open",
        status: "approved",
        status_since: NOW - 2 * HOUR,
        checks: CHECKS.passed,
      },
      { kind: "approved", mark: "go", word: "Approved", tone: "go", at: NOW - 2 * HOUR, label: "Approved for 2h", gap: null },
    ],
    [
      "approved just now",
      { state: "open", status: "approved", status_since: NOW - 20, checks: CHECKS.passed },
      { kind: "approved", mark: "go", word: "Approved", tone: "go", at: NOW - 20, label: "Approved just now", gap: null },
    ],
    [
      "in review",
      {
        state: "open",
        status: "in_review",
        status_since: NOW - 5 * HOUR,
        reviewers: [makeTestReviewerState("ada", "commented"), makeTestReviewerState("chi", "pending")],
      },
      { kind: "in_review", mark: "review", word: "In review", tone: "review", at: NOW - 5 * HOUR, label: "In review for 5h", gap: null },
    ],
    [
      "in review once a review was dismissed",
      {
        state: "open",
        status: "in_review",
        status_since: NOW - 5 * HOUR,
        reviewers: [makeTestReviewerState("ada", "dismissed")],
      },
      { kind: "in_review", mark: "review", word: "In review", tone: "review", at: NOW - 5 * HOUR, label: "In review for 5h", gap: null },
    ],
    [
      "ready for review while nobody has reviewed it",
      {
        state: "open",
        status: "in_review",
        status_since: NOW - 5 * HOUR,
        reviewers: [makeTestReviewerState("ada", "pending")],
      },
      {
        kind: "ready_for_review",
        mark: "review",
        word: "Ready for review",
        tone: "review",
        at: NOW - 5 * HOUR,
        label: "Ready for review for 5h",
        gap: null,
      },
    ],
    [
      "ready for review when only a bot has reviewed it",
      {
        state: "open",
        status: "in_review",
        status_since: NOW - 5 * HOUR,
        reviewers: [makeTestReviewerState("bot", "commented", { kind: "bot" })],
      },
      {
        kind: "ready_for_review",
        mark: "review",
        word: "Ready for review",
        tone: "review",
        at: NOW - 5 * HOUR,
        label: "Ready for review for 5h",
        gap: null,
      },
    ],
  ] satisfies Array<[string, Partial<Row>, Standing]>)("row that is %s", (_name, row, expected) => {
    expect(standing(makeTestRow(row), NOW)).toEqual(expected);
  });

  it("uses conflicts on a draft, an approved row and someone else's row", () => {
    const draft = makeTestRow({
      status: "draft",
      state: "open",
      has_conflicts: true,
      asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
    });
    expect(standing(draft, NOW).mark).toBe("draft");

    const approved = makeTestRow({
      status: "approved",
      state: "open",
      has_conflicts: true,
      base_branch: "main",
      asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
    });
    expect(standing(approved, NOW)).toMatchObject({
      mark: "conflicts",
      word: "Conflicts",
      tone: "stop",
      at: NOW - 2 * DAY,
      label: "Conflicts with main for 2d",
      gap: null,
    });

    const someoneElses = makeTestRow({
      status: "in_review",
      state: "open",
      is_yours: false,
      has_conflicts: true,
      base_branch: "trunk",
    });
    expect(standing(someoneElses, NOW)).toMatchObject({
      mark: "conflicts",
      word: "Conflicts",
      at: null,
      label: "Conflicts with trunk",
    });
  });

  it.each([
    [1, "1st"],
    [2, "2nd"],
    [3, "3rd"],
    [4, "4th"],
    [11, "11th"],
    [12, "12th"],
    [13, "13th"],
    [21, "21st"],
    [22, "22nd"],
    [23, "23rd"],
    [111, "111th"],
  ] as const)("queued position %i reads %s", (position, word) => {
    const row = makeTestRow({
      status: "queued",
      queue: { position, entered_at: NOW - 100, estimated_seconds: null },
    });
    expect(standing(row, NOW).word).toBe(`Queued, ${word}`);
  });
});

describe("standing gaps", () => {
  function approvedRow(overrides: Partial<Row>) {
    return makeTestRow({ state: "open", status: "approved", status_since: NOW - 2 * HOUR, ...overrides });
  }

  it.each([
    [
      "a failed check",
      { checks: { state: "failed", total: 4, passed: 3, failed: 1, running: 0 } },
      "but a check failed",
    ],
    [
      "two failed checks",
      { checks: { state: "failed", total: 4, passed: 2, failed: 2, running: 0 } },
      "but 2 checks failed",
    ],
    ["checks still running", { checks: CHECKS.running }, "but the checks are still running"],
    ["checks not started", { checks: CHECKS.none, waiting: [makeTestWaiting({ kind: "checks" })] }, "but the checks haven't started yet"],
    [
      "behind the base branch",
      { checks: CHECKS.passed, base_branch: "main", asks: [makeTestAsk({ kind: "behind" })] },
      "but it's out of date with main",
    ],
    [
      "a branch rule",
      { checks: CHECKS.passed, asks: [makeTestAsk({ kind: "blocked" })] },
      "but a branch rule blocks the merge",
    ],
    [
      "auto merge",
      { checks: CHECKS.passed, waiting: [makeTestWaiting({ kind: "auto_merge" })] },
      "and it merges by itself once everything passes",
    ],
    [
      "GitHub still working it out",
      { checks: CHECKS.passed, section: "waiting", waiting: [] },
      "but GitHub is still working out whether it can be merged",
    ],
  ] satisfies Array<[string, Partial<Row>, string]>)("adds %s", (_name, overrides, expected) => {
    const state = standing(approvedRow(overrides), NOW);
    expect(state.mark).toBe("almost");
    expect(state.gap).toBe(expected);
    expect(standingText(state)).toBe(`Approved for 2h, ${expected}`);
  });

  it.each([
    [
      "failed checks before a waiting check",
      {
        checks: { state: "failed", total: 2, passed: 1, failed: 1, running: 0 },
        waiting: [makeTestWaiting({ kind: "checks" }), makeTestWaiting({ kind: "auto_merge" })],
        asks: [makeTestAsk({ kind: "behind" }), makeTestAsk({ kind: "blocked" })],
      },
      "but a check failed",
    ],
    [
      "running checks before a waiting check",
      {
        checks: CHECKS.running,
        waiting: [makeTestWaiting({ kind: "checks" }), makeTestWaiting({ kind: "auto_merge" })],
        asks: [makeTestAsk({ kind: "behind" })],
      },
      "but the checks are still running",
    ],
    [
      "a waiting check before a behind ask",
      {
        checks: CHECKS.none,
        waiting: [makeTestWaiting({ kind: "checks" }), makeTestWaiting({ kind: "auto_merge" })],
        asks: [makeTestAsk({ kind: "behind" }), makeTestAsk({ kind: "blocked" })],
      },
      "but the checks haven't started yet",
    ],
    [
      "behind before blocked",
      {
        checks: CHECKS.passed,
        waiting: [makeTestWaiting({ kind: "auto_merge" })],
        asks: [makeTestAsk({ kind: "behind" }), makeTestAsk({ kind: "blocked" })],
      },
      "but it's out of date with main",
    ],
    [
      "blocked before auto merge",
      {
        checks: CHECKS.passed,
        waiting: [makeTestWaiting({ kind: "auto_merge" })],
        asks: [makeTestAsk({ kind: "blocked" })],
      },
      "but a branch rule blocks the merge",
    ],
    [
      "auto merge before an empty waiting section",
      {
        checks: CHECKS.passed,
        section: "waiting",
        waiting: [makeTestWaiting({ kind: "auto_merge" })],
      },
      "and it merges by itself once everything passes",
    ],
  ] satisfies Array<[string, Partial<Row>, string]>)("keeps the first gap: %s", (_name, overrides, expected) => {
    expect(standing(approvedRow(overrides), NOW).gap).toBe(expected);
  });

  it.each([
    ["a maintainer waiting", { checks: CHECKS.passed, waiting: [makeTestWaiting({ kind: "maintainer" })] }],
    ["another review waiting", { checks: CHECKS.passed, waiting: [makeTestWaiting({ kind: "review" })] }],
  ] satisfies Array<[string, Partial<Row>]>)("does not count %s as a gap", (_name, overrides) => {
    const state = standing(approvedRow(overrides), NOW);
    expect(state.mark).toBe("go");
    expect(state.gap).toBeNull();
  });

  it("reports conflicts on the approved pill when standings drops the conflicts mark", () => {
    const row = approvedRow({
      has_conflicts: true,
      base_branch: "main",
      checks: CHECKS.passed,
      asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
    });
    const [, own] = standings(row, NOW);
    expect(own).toMatchObject({ mark: "almost", label: "Approved for 2h", gap: "but it conflicts with main" });
  });
});

describe("standings", () => {
  it("returns one pill without conflicts", () => {
    const row = makeTestRow({ state: "open", status: "approved", status_since: NOW - 2 * HOUR });
    expect(standings(row, NOW)).toEqual([standing(row, NOW)]);
  });

  it("puts conflicts first, then how it would stand without them", () => {
    const row = makeTestRow({
      state: "open",
      status: "approved",
      status_since: NOW - 3 * DAY,
      has_conflicts: true,
      base_branch: "main",
      checks: CHECKS.passed,
      asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
    });
    const result = standings(row, NOW);
    expect(result).toHaveLength(2);
    expect(result[0]).toMatchObject({ mark: "conflicts", label: "Conflicts with main for 2d" });
    expect(result[1]).toMatchObject({ mark: "almost", label: "Approved for 3d", gap: "but it conflicts with main" });
  });

  it.each(["draft", "queued"] as const)("keeps the status first on an open %s", (status) => {
    const row = makeTestRow({
      state: "open",
      status,
      status_since: NOW - 40 * 60,
      has_conflicts: true,
      base_branch: "main",
      queue: status === "queued" ? { position: 1, entered_at: NOW - 60, estimated_seconds: null } : null,
      asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
    });
    const result = standings(row, NOW);
    expect(result.map((item) => item.mark)).toEqual([status, "conflicts"]);
  });

  it.each(["merged", "closed"] as const)("returns one pill on a %s row", (status) => {
    const row = makeTestRow({
      state: status === "merged" ? "merged" : "closed",
      status,
      has_conflicts: true,
      asks: [makeTestAsk({ kind: "conflicts" })],
    });
    expect(standings(row, NOW)).toEqual([standing(row, NOW)]);
  });

  it("keeps changes requested second behind conflicts", () => {
    const row = makeTestRow({
      state: "open",
      status: "changes_requested",
      status_since: NOW - 4 * HOUR,
      has_conflicts: true,
      base_branch: "main",
      asks: [makeTestAsk({ kind: "conflicts" })],
    });
    expect(standings(row, NOW).map((item) => item.mark)).toEqual(["conflicts", "stop"]);
  });
});

describe("stateKind", () => {
  it.each([
    [{ state: "open", status: "in_review" }, "open"],
    [{ state: "open", status: "approved" }, "open"],
    [{ state: "open", status: "changes_requested" }, "open"],
    [{ state: "open", status: "draft" }, "draft"],
    [{ state: "open", status: "queued" }, "queued"],
    [{ state: "merged", status: "merged" }, "merged"],
    [{ state: "closed", status: "closed" }, "closed"],
  ] as const)("reads %j as %s", (row, expected) => {
    expect(stateKind(row)).toBe(expected);
  });
});

describe("stateTime", () => {
  it.each([
    ["open", { state: "open", status: "approved" }, null],
    ["queued", { state: "open", status: "queued" }, null],
    ["a draft", { state: "open", status: "draft" }, "for 2d"],
    ["merged", { state: "merged", status: "merged" }, "2d ago"],
    ["closed", { state: "closed", status: "closed" }, "2d ago"],
  ] satisfies Array<[string, Partial<Row>, string | null]>)("for %s", (_name, row, expected) => {
    expect(stateTime(makeTestRow({ ...row, status_since: NOW - 2 * DAY }), NOW)).toBe(expected);
  });
});

describe("paneStandings", () => {
  const conflicts = {
    has_conflicts: true,
    base_branch: "main",
    asks: [makeTestAsk({ kind: "conflicts", at: NOW - 2 * DAY })],
  } satisfies Partial<Row>;

  function words(overrides: Partial<Row>): readonly string[] {
    return paneStandings(makeTestRow({ status_since: NOW - 3 * HOUR, ...overrides }), NOW).map((item) => item.word);
  }

  it.each(["merged", "closed"] as const)("leaves a %s one to its state", (over) => {
    expect(words({ state: over, status: over, ...conflicts })).toEqual([]);
  });

  it("leaves a draft to its state, and names its conflicts", () => {
    expect(words({ status: "draft" })).toEqual([]);
    expect(words({ status: "draft", ...conflicts })).toEqual(["Conflicts"]);
  });

  it("gives the place in the merge queue", () => {
    const queue = { position: 2, entered_at: NOW - 600, estimated_seconds: null };
    expect(words({ status: "queued", queue })).toEqual(["2nd in the queue"]);
    expect(words({ status: "queued", queue: null })).toEqual([]);
  });

  it("puts conflicts in front of how it would stand without them", () => {
    expect(words({ status: "approved" })).toEqual(["Approved"]);
    expect(words({ status: "approved", ...conflicts })).toEqual(["Conflicts", "Approved"]);
  });
});

describe("counts", () => {
  it.each([
    [{ needs_you: 0, open: 0, resolved: 0 }, null],
    [{ needs_you: 1, open: 2, resolved: 3 }, { done: 3, total: 6, tone: "talk" }],
    [{ needs_you: 0, open: 2, resolved: 3 }, { done: 3, total: 5, tone: null }],
    [{ needs_you: 0, open: 0, resolved: 3 }, { done: 3, total: 3, tone: "go" }],
  ] as const)("counts the threads %j", (threads, expected) => {
    expect(threadsCount(threads)).toEqual(expected);
  });

  it.each([
    ["nobody", [], null],
    ["only a bot", [makeTestReviewerState("bot", "approved", { kind: "bot" })], null],
    ["nobody has answered", [makeTestReviewerState("ada", "pending")], { done: 0, total: 1, tone: null }],
    [
      "one of two approved, and a bot",
      [
        makeTestReviewerState("ada", "approved"),
        makeTestReviewerState("chi", "commented"),
        makeTestReviewerState("bot", "approved", { kind: "bot" }),
      ],
      { done: 1, total: 2, tone: null },
    ],
    [
      "one wants changes",
      [makeTestReviewerState("ada", "approved"), makeTestReviewerState("chi", "changes_requested")],
      { done: 1, total: 2, tone: "stop" },
    ],
    ["everybody approved", [makeTestReviewerState("ada", "approved")], { done: 1, total: 1, tone: "go" }],
  ] satisfies Array<[string, readonly ReviewerState[], Count | null]>)(
    "counts the approvals when %s",
    (_name, reviewers, expected) => {
      expect(approvalsCount(reviewers)).toEqual(expected);
    },
  );

  it.each([
    [CHECKS.none, null],
    [CHECKS.running, { done: 8, total: 14, tone: null }],
    [CHECKS.failed, { done: 29, total: 31, tone: "stop" }],
    [CHECKS.passed, { done: 12, total: 12, tone: "go" }],
  ] as const)("counts the checks %j", (checks, expected) => {
    expect(checksCount(checks)).toEqual(expected);
  });
});

describe("threads", () => {
  it.each([
    [{ needs_you: 0, open: 0, resolved: 0 }, "No threads", [], 0],
    [{ needs_you: 1, open: 0, resolved: 0 }, "Threads: 1 needs you", [{ kind: "you", count: 1 }], 0.125],
    [
      { needs_you: 3, open: 2, resolved: 7 },
      "Threads: 3 need you, 2 open, 7 resolved",
      [
        { kind: "you", count: 3 },
        { kind: "open", count: 2 },
        { kind: "resolved", count: 7 },
      ],
      1,
    ],
    [
      { needs_you: 0, open: 2, resolved: 1 },
      "Threads: 2 open, 1 resolved",
      [
        { kind: "open", count: 2 },
        { kind: "resolved", count: 1 },
      ],
      0.375,
    ],
    [{ needs_you: 0, open: 0, resolved: 1 }, "The only thread is resolved", [{ kind: "resolved", count: 1 }], 0.125],
    [
      { needs_you: 0, open: 0, resolved: 9 },
      "All 9 threads are resolved",
      [{ kind: "resolved", count: 9 }],
      1,
    ],
    [{ needs_you: 0, open: 0, resolved: 40 }, "All 40 threads are resolved", [{ kind: "resolved", count: 40 }], 1],
  ] as const)("describes %j", (threads, label, parts, length) => {
    expect(threadsLabel(threads)).toBe(label);
    expect(threadParts(threads)).toEqual(parts);
    expect(threadsLength(threads)).toBe(length);
  });
});

describe("reviewers", () => {
  const ada = makeTestReviewerState("ada", "approved");
  const ben = makeTestReviewerState("ben-okafor", "changes_requested");
  const chi = makeTestReviewerState("chi", "commented");
  const dana = makeTestReviewerState("dana-k", "dismissed");
  const farah = makeTestReviewerState("farah-h", "pending");
  const you = makeTestReviewerState("me", "pending", { isYou: true });

  it("puts you first and keeps the rest in order", () => {
    expect(orderReviewers([ada, ben, you, chi])).toEqual([you, ada, ben, chi]);
  });

  it.each([
    [farah, "farah-h was asked"],
    [ada, "ada approved"],
    [ben, "ben-okafor requested changes"],
    [chi, "chi commented"],
    [dana, "dana-k's review was dismissed"],
    [you, "you were asked"],
    [makeTestReviewerState("me", "approved", { isYou: true }), "you approved"],
    [makeTestReviewerState("me", "changes_requested", { isYou: true }), "you requested changes"],
    [makeTestReviewerState("me", "commented", { isYou: true }), "you commented"],
    [makeTestReviewerState("me", "dismissed", { isYou: true }), "your review was dismissed"],
    [makeTestReviewerState("acme/platform", "pending", { kind: "team" }), "acme/platform was asked"],
    [makeTestReviewerState("", "pending"), "a hidden reviewer was asked"],
  ] satisfies readonly [ReviewerState, string][])("describes %j as %s", (state, expected) => {
    expect(reviewerSentence(state)).toBe(expected);
  });

  it("labels the reviewers with you first", () => {
    expect(reviewersLabel([ada, you])).toBe("Reviewers: you were asked, ada approved");
    expect(reviewersLabel([])).toBe("No reviewers");
  });

  it.each([
    [[], "Nobody was asked"],
    [[makeTestReviewerState("bot", "approved", { kind: "bot" })], "Only bots"],
    [[makeTestReviewerState("ada", "changes_requested")], "Wants changes"],
    [[makeTestReviewerState("ada", "changes_requested"), farah], "1 wants changes"],
    [[makeTestReviewerState("ada", "changes_requested"), ben], "2 want changes"],
    [[ada], "Approved"],
    [[ada, farah, chi], "1 of 3 approved"],
    [[ada, makeTestReviewerState("ben", "approved"), farah], "2 of 3 approved"],
    [[chi], "Commented"],
    [[chi, farah], "1 of 2 commented"],
    [[farah], "Not reviewed"],
    [
      [farah, makeTestReviewerState("chi", "pending"), makeTestReviewerState("emeka", "pending")],
      "0 of 3 reviewed",
    ],
    [[ada, farah, makeTestReviewerState("bot", "changes_requested", { kind: "bot" })], "1 of 2 approved"],
  ] satisfies readonly [readonly ReviewerState[], string][])("reviews words for %j", (reviewers, expected) => {
    const words = reviewsWords(reviewers);
    expect(segmentsText(words)).toBe(expected);
  });

  it("makes the first number in reviews words strong", () => {
    const words = reviewsWords([ada, farah, chi]);
    expect(words[0]).toEqual({ kind: "strong", text: "1" });
    const waiting = reviewsWords([
      farah,
      makeTestReviewerState("chi", "pending"),
      makeTestReviewerState("emeka", "pending"),
    ]);
    expect(waiting[0]).toEqual({ kind: "strong", text: "0" });
  });
});

describe("checks", () => {
  it("knows when checks are expected but none has started", () => {
    expect(
      checksStarting(makeTestRow({ checks: CHECKS.none, waiting: [makeTestWaiting({ kind: "checks" })] })),
    ).toBe(true);
    expect(checksStarting(makeTestRow({ checks: CHECKS.none }))).toBe(false);
    expect(
      checksStarting(
        makeTestRow({ checks: CHECKS.running, waiting: [makeTestWaiting({ kind: "checks" })] }),
      ),
    ).toBe(false);
  });

  it.each([
    ["none", CHECKS.none, []],
    ["running", CHECKS.running, [{ kind: "running", count: 8 }, { kind: "left", count: 6 }]],
    ["running one", CHECKS.runningOne, [{ kind: "left", count: 1 }]],
    ["failed", CHECKS.failed, [{ kind: "failed", count: 2 }, { kind: "finished", count: 29 }]],
    [
      "failed with others running",
      CHECKS.failedRunningOne,
      [{ kind: "failed", count: 2 }, { kind: "finished", count: 24 }, { kind: "left", count: 5 }],
    ],
    ["passed", CHECKS.passed, [{ kind: "finished", count: 12 }]],
    ["passed one", CHECKS.passedOne, [{ kind: "finished", count: 1 }]],
  ] as const)("parts for %s", (_name, checks, parts) => {
    expect(checkParts(checks)).toEqual(parts);
  });

  it.each([
    [CHECKS.none, false, "No checks"],
    [CHECKS.none, true, "The checks haven't started yet"],
    [CHECKS.passedOne, false, "The check passed"],
    [CHECKS.passed, false, "All 12 checks passed"],
    [CHECKS.runningOne, false, "The check is running"],
    [CHECKS.running, false, "8 of 14 checks finished"],
    [CHECKS.failedOne, false, "The check failed"],
    [CHECKS.failed, false, "2 of 31 checks failed"],
    [CHECKS.failedStillOne, false, "1 of 3 checks failed, 1 is still running"],
    [CHECKS.failedRunningOne, false, "2 of 31 checks failed, 5 are still running"],
  ] as const)("labels checks %j (starting: %s)", (checks, starting, expected) => {
    expect(checksLabel(checks, starting)).toBe(expected);
  });

  it.each([
    [CHECKS.none, false, "No checks"],
    [CHECKS.none, true, "Not started yet"],
    [CHECKS.passedOne, false, "The check passed"],
    [CHECKS.runningOne, false, "The check is running"],
    [CHECKS.failedOne, false, "The check failed"],
    [CHECKS.failed, false, "2 of 31 failed"],
    [CHECKS.running, false, "8 of 14 finished"],
    [CHECKS.passed, false, "All 12 passed"],
  ] as const)("words for checks %j (starting: %s)", (checks, starting, expected) => {
    expect(segmentsText(checksWords(checks, starting))).toBe(expected);
  });

  it("makes the count strong in checks words", () => {
    expect(checksWords(CHECKS.failed)[0]).toEqual({ kind: "strong", text: "2" });
    expect(checksWords(CHECKS.running)[0]).toEqual({ kind: "strong", text: "8" });
    expect(checksWords(CHECKS.passed)[1]).toEqual({ kind: "strong", text: "12" });
  });
});

describe("old", () => {
  it("is false one second before a week and true at a week", () => {
    expect(isOld(NOW - WEEK + 1, NOW)).toBe(false);
    expect(isOld(NOW - WEEK, NOW)).toBe(true);
    expect(isOld(NOW, NOW)).toBe(false);
  });
});

describe("waitingText", () => {
  it("returns null when there is nothing to say", () => {
    expect(waitingText(makeTestRow({ section: "needs_review", waiting: [] }))).toBeNull();
    expect(waitingText(makeTestRow({ section: null, waiting: [] }))).toBeNull();
  });

  it("says GitHub is still working it out for an empty waiting section", () => {
    expect(waitingText(makeTestRow({ section: "waiting", waiting: [] }))).toEqual({
      before: "GitHub is still working out whether it can be merged",
      at: null,
      after: "",
    });
  });

  it.each([
    [
      "review with names",
      { waiting: [makeTestWaiting({ kind: "review", reviewers: [{ kind: "person", name: "emeka", avatar_url: null }, { kind: "team", name: "acme/platform", avatar_url: null }] })] },
      "Waiting for emeka and acme/platform",
    ],
    ["review without names", { waiting: [makeTestWaiting({ kind: "review" })] }, "Needs another approval"],
    ["nobody asked", { waiting: [makeTestWaiting({ kind: "nobody_asked" })] }, "Nobody was asked to review it yet"],
    [
      "checks",
      { waiting: [makeTestWaiting({ kind: "checks", done: 8, total: 14 })] },
      "8 of 14 checks finished",
    ],
    [
      "checks not started",
      { waiting: [makeTestWaiting({ kind: "checks", done: 0, total: 0 })] },
      "Waiting for the checks to start",
    ],
    ["auto merge", { waiting: [makeTestWaiting({ kind: "auto_merge" })] }, "Merges by itself once everything passes"],
    ["maintainer", { waiting: [makeTestWaiting({ kind: "maintainer" })] }, "A maintainer has to merge it"],
    ["queue", { waiting: [makeTestWaiting({ kind: "queue", done: 2 })] }, "Number 2 in the merge queue"],
    [
      "author",
      { author: makeTestPerson("emeka"), waiting: [makeTestWaiting({ kind: "author" })] },
      "Waiting for emeka to act on your review",
    ],
    [
      "author without a login",
      { author: null, waiting: [makeTestWaiting({ kind: "author" })] },
      "Waiting for the author to act on your review",
    ],
  ] satisfies Array<[string, Partial<Row>, string]>)("describes %s", (_name, overrides, expected) => {
    const row = makeTestRow({ status_since: NOW - 1800, ...overrides });
    expect(waitingText(row)).toEqual({ before: expected, at: NOW - 1800, after: "" });
  });

  it("puts the oldest known time behind its own item", () => {
    const row = makeTestRow({
      status_since: NOW - 100,
      waiting: [
        makeTestWaiting({ kind: "review", since: NOW - 3600, reviewers: [{ kind: "person", name: "emeka", avatar_url: null }] }),
        makeTestWaiting({ kind: "checks", since: NOW - 7200, done: 12, total: 30 }),
        makeTestWaiting({ kind: "auto_merge", since: NOW - 1800 }),
      ],
    });
    expect(waitingText(row)).toEqual({
      before: "Waiting for emeka \u00b7 12 of 30 checks finished",
      at: NOW - 7200,
      after: "Merges by itself once everything passes",
    });
  });

  it("uses only known times and picks the oldest of two", () => {
    const row = makeTestRow({
      status_since: NOW - 100,
      waiting: [
        makeTestWaiting({ kind: "maintainer", since: null }),
        makeTestWaiting({ kind: "checks", since: NOW - 3600, done: 8, total: 14 }),
        makeTestWaiting({ kind: "review", since: NOW - 1800 }),
      ],
    });
    expect(waitingText(row)).toEqual({
      before: "A maintainer has to merge it \u00b7 8 of 14 checks finished",
      at: NOW - 3600,
      after: "Needs another approval",
    });
  });

  it("falls back to the row's status time behind the first item when no since is known", () => {
    const row = makeTestRow({
      status_since: NOW - 900,
      waiting: [
        makeTestWaiting({ kind: "nobody_asked", since: null }),
        makeTestWaiting({ kind: "auto_merge", since: null }),
      ],
    });
    expect(waitingText(row)).toEqual({
      before: "Nobody was asked to review it yet",
      at: NOW - 900,
      after: "Merges by itself once everything passes",
    });
  });
});
