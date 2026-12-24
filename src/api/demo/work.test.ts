import { describe, expect, it } from "vitest";

import type { Person, WorkNumbers, WorkSpan } from "../types";
import { workSpan, type WorkRange } from "@/lib/workSpan";
import { createDemoBackend } from "./index";
import { createDemoState } from "./scenarios";
import { historyStatuses, workStats } from "./work";
import {
  countWork,
  emptyWorkNumbers,
  type DemoPastPullRequest,
  type DemoPastReview,
} from "./workCount";

const NOW = Math.floor(new Date(2026, 11, 24, 12, 0).getTime() / 1000);
const RANGES: readonly WorkRange[] = ["week", "month", "quarter", "year"];

const SELF: Person = { login: "you", avatar_url: "https://example.test/you.png", is_bot: false };
const ADA: Person = { login: "ada", avatar_url: "https://example.test/ada.png", is_bot: false };
const BEN: Person = { login: "ben-okafor", avatar_url: null, is_bot: false };
const BOT: Person = { login: "renovate", avatar_url: null, is_bot: true };

function past(
  overrides: Partial<DemoPastPullRequest> = {},
): DemoPastPullRequest {
  return {
    id: "PR_1",
    owner: "acme",
    repo: "web",
    number: 1,
    url: "https://github.com/acme/web/pull/1",
    title: "Fix it",
    author: SELF,
    is_yours: true,
    state: "merged",
    is_draft: false,
    opened_at: 1000,
    updated_at: 2000,
    closed_at: 2000,
    additions: 10,
    deletions: 4,
    draft_changes: [],
    asked_at: [],
    reviews: [],
    ...overrides,
  };
}

function review(overrides: Partial<DemoPastReview> = {}): DemoPastReview {
  return { author: ADA, state: "approved", at: 1500, comments: 0, ...overrides };
}

function emptySpan(): WorkNumbers {
  return emptyWorkNumbers();
}

function expectSums(stats: ReturnType<typeof workStats>, span: WorkSpan): void {
  expect(stats.parts).toHaveLength(span.edges.length - 1);
  stats.parts.forEach((part, index) => {
    expect(part.from).toBe(span.edges[index]);
  });
  expect(stats.parts.reduce((sum, part) => sum + part.merged, 0)).toBe(stats.now.merged);
  expect(stats.parts.reduce((sum, part) => sum + part.reviewed, 0)).toBe(stats.now.reviewed);
  expect(stats.merged).toHaveLength(stats.now.merged);
  expect(stats.reviewed).toHaveLength(stats.now.reviewed);
  expect(stats.now.approved + stats.now.changes_requested + stats.now.commented).toBe(
    stats.now.reviewed,
  );
  expect(stats.now.merged_first_try).toBeLessThanOrEqual(stats.now.merged_after_review);
  expect(stats.now.merged_after_review).toBeLessThanOrEqual(stats.now.merged);
  expect(stats.repositories.reduce((sum, repo) => sum + repo.merged, 0)).toBe(stats.now.merged);
  expect(stats.repositories.reduce((sum, repo) => sum + repo.reviewed, 0)).toBe(
    stats.now.reviewed,
  );
}

describe("demo work stats", () => {
  it("keeps every total, part, verdict and list adding up for all ranges and accounts", () => {
    const state = createDemoState("two-accounts", NOW);
    for (const range of RANGES) {
      const span = workSpan(range, NOW);
      for (const accountId of [1, 2, null] as const) {
        const stats = workStats(state, accountId, span);
        expectSums(stats, span);
        expect(stats.merged.every((item) => item.state === "merged")).toBe(true);
        expect(stats.merged.every((item) => item.owner.length > 0 && item.url.includes("/pull/"))).toBe(true);
        expect(stats.people.every((person) => !person.person.is_bot)).toBe(true);
        expect(stats.people.every((person) => person.person.login !== "you")).toBe(true);
      }
    }
  });

  it("has about 20 merged and 40 reviewed a month for the first account and a third for the second", () => {
    const state = createDemoState("two-accounts", NOW);
    const span = workSpan("month", NOW);
    const first = workStats(state, 1, span);
    const second = workStats(state, 2, span);
    expect(first.now.merged).toBeGreaterThanOrEqual(10);
    expect(first.now.merged).toBeLessThanOrEqual(35);
    expect(first.now.reviewed).toBeGreaterThanOrEqual(20);
    expect(first.now.reviewed).toBeLessThanOrEqual(70);
    expect(second.now.merged).toBeGreaterThan(0);
    expect(second.now.merged).toBeLessThanOrEqual(Math.ceil(first.now.merged / 2));
    expect(second.now.reviewed).toBeGreaterThan(0);
    expect(second.now.reviewed).toBeLessThanOrEqual(Math.ceil(first.now.reviewed / 2));
  });

  it("uses at least 30 different real-looking titles", () => {
    const state = createDemoState("default", NOW);
    const stats = workStats(state, 1, workSpan("year", NOW));
    const titles = new Set([...stats.merged, ...stats.reviewed].map((item) => item.title));
    expect(titles.size).toBeGreaterThanOrEqual(30);
  });

  it("is always the same for the same day", async () => {
    const firstState = createDemoState("default", NOW);
    const secondState = createDemoState("default", NOW);
    const span = workSpan("month", NOW);
    const first = workStats(firstState, 1, span);
    const second = workStats(secondState, 1, span);
    expect(first).toEqual(second);
    const firstBackend = createDemoBackend("default");
    const secondBackend = createDemoBackend("default");
    expect(await firstBackend.getWorkStats(1, span)).toEqual(
      await secondBackend.getWorkStats(1, span),
    );
  });

  it("includes the demo's own merged and closed pull requests", () => {
    const state = createDemoState("default", NOW);
    const stats = workStats(state, 1, workSpan("month", NOW));
    expect(
      stats.merged.some((item) => item.owner === "acme" && item.repo === "web" && item.number === 450),
    ).toBe(true);
    expect(stats.now.closed).toBeGreaterThanOrEqual(1);
    expect(
      stats.merged.some((item) => item.title === "Add the release notes script"),
    ).toBe(true);
  });

  it("is empty for empty, new and quiet with a complete status", () => {
    for (const scenario of ["empty", "quiet"] as const) {
      const state = createDemoState(scenario, NOW);
      for (const range of RANGES) {
        const span = workSpan(range, NOW);
        const stats = workStats(state, null, span);
        expect(stats.now).toEqual(emptySpan());
        expect(stats.before).toEqual(emptySpan());
        expect(stats.merged).toEqual([]);
        expect(stats.reviewed).toEqual([]);
        expect(stats.parts.every((part) => part.merged === 0 && part.reviewed === 0)).toBe(true);
      }
      const statuses = historyStatuses(state, null);
      expect(statuses.length).toBeGreaterThan(0);
      expect(statuses.every((status) => status.known_since === 0 && status.problem === null)).toBe(
        true,
      );
    }
    const fresh = createDemoState("new", NOW);
    expect(historyStatuses(fresh, null)).toEqual([]);
    expect(workStats(fresh, null, workSpan("month", NOW)).now.merged).toBe(0);
  });

  it("gives first-sync its loading progress and known_since", () => {
    const state = createDemoState("first-sync", NOW);
    const statuses = historyStatuses(state, null);
    expect(statuses).toHaveLength(1);
    expect(statuses[0]).toMatchObject({
      progress: { done: 120, total: 525 },
      problem: null,
    });
    expect(statuses[0]?.known_since).toBe(NOW - 12 * 86_400);
  });

  it.each([
    ["offline", "offline"],
    ["outage", "outage"],
    ["limited", "rate_limited"],
    ["signed-out", "signed_out"],
    ["keychain", "keychain"],
    ["unexpected", "unexpected"],
  ] as const)("puts %s's problem in the history status", (scenario, problem) => {
    const state = createDemoState(scenario, NOW);
    const statuses = historyStatuses(state, 100);
    expect(statuses[0]?.problem).toBe(problem);
    expect(statuses[0]?.known_since).toBeNull();
  });

  it("gives a default status its known_since once loaded", () => {
    const state = createDemoState("default", NOW);
    expect(historyStatuses(state, null)[0]?.known_since).toBeNull();
    expect(historyStatuses(state, 1234)[0]?.known_since).toBe(1234);
  });

  it("sums both accounts when all are chosen", () => {
    const state = createDemoState("two-accounts", NOW);
    const span = workSpan("month", NOW);
    const first = workStats(state, 1, span);
    const second = workStats(state, 2, span);
    const all = workStats(state, null, span);
    expect(all.now.merged).toBe(first.now.merged + second.now.merged);
    expect(all.now.reviewed).toBe(first.now.reviewed + second.now.reviewed);
  });
});

describe("countWork definitions", () => {
  it("excludes bot-only reviews and picks up first try and changes requested", () => {
    const span: WorkSpan = { previous_from: 0, edges: [1000, 3000] };
    const entries: DemoPastPullRequest[] = [
      past({
        id: "PR_bot",
        number: 1,
        url: "https://github.com/acme/web/pull/1",
        closed_at: 2000,
        updated_at: 2000,
        reviews: [review({ author: BOT, at: 1500, state: "approved" })],
      }),
      past({
        id: "PR_changes",
        number: 2,
        url: "https://github.com/acme/web/pull/2",
        closed_at: 2200,
        updated_at: 2200,
        reviews: [
          review({ author: ADA, at: 1600, state: "changes_requested" }),
          review({ author: BEN, at: 1800, state: "approved" }),
        ],
      }),
      past({
        id: "PR_first",
        number: 3,
        url: "https://github.com/acme/web/pull/3",
        closed_at: 2400,
        updated_at: 2400,
        reviews: [review({ author: BEN, at: 1700, state: "approved" })],
      }),
    ];
    const stats = countWork(entries, span);
    expect(stats.now.merged).toBe(3);
    expect(stats.now.merged_after_review).toBe(2);
    expect(stats.now.merged_first_try).toBe(1);
    expect(stats.merged.find((item) => item.number === 1)?.verdict).toBeNull();
    expect(stats.merged.find((item) => item.number === 2)?.verdict).toBe("changes_requested");
    expect(stats.merged.find((item) => item.number === 3)?.verdict).toBe("approved");
    expect(stats.now.merge_seconds).toBe(1200);
    expect(stats.now.first_review_seconds).toBe(600);
    expect(stats.people.map((person) => person.person.login).sort()).toEqual(["ada", "ben-okafor"]);
  });

  it("counts ready time from draft changes and handles closed without merging", () => {
    const span: WorkSpan = { previous_from: 0, edges: [1000, 3000] };
    const stats = countWork(
      [
        past({
          id: "PR_draft",
          closed_at: 2000,
          updated_at: 2000,
          draft_changes: [{ at: 1800, is_draft: false }],
        }),
        past({
          id: "PR_closed",
          number: 2,
          url: "https://github.com/acme/web/pull/2",
          state: "closed",
          closed_at: 2100,
          updated_at: 2100,
        }),
        past({
          id: "PR_outside",
          number: 3,
          url: "https://github.com/acme/web/pull/3",
          opened_at: 100,
          closed_at: 500,
          updated_at: 500,
        }),
      ],
      span,
    );
    expect(stats.now.opened).toBe(2);
    expect(stats.now.merged).toBe(1);
    expect(stats.now.closed).toBe(1);
    expect(stats.now.merge_seconds).toBe(200);
    expect(stats.parts[0]).toEqual({ from: 1000, merged: 1, reviewed: 0 });
  });

  it("counts reviewed pull requests once by first review, last verdict and comments", () => {
    const span: WorkSpan = { previous_from: 0, edges: [1000, 2000, 3000] };
    const other: DemoPastPullRequest = past({
      id: "PR_other",
      number: 9,
      url: "https://github.com/acme/web/pull/9",
      author: BEN,
      is_yours: false,
      state: "open",
      opened_at: 800,
      closed_at: null,
      updated_at: 2600,
      asked_at: [1100, 1150],
      reviews: [
        { author: null, state: "commented", at: 1300, comments: 2 },
        { author: null, state: "approved", at: 1900, comments: 3 },
        { author: null, state: "dismissed", at: 2400, comments: 1 },
      ],
    });
    const stats = countWork([other], span);
    expect(stats.now.reviewed).toBe(1);
    expect(stats.now.approved).toBe(1);
    expect(stats.now.changes_requested).toBe(0);
    expect(stats.now.commented).toBe(0);
    expect(stats.now.code_comments).toBe(6);
    expect(stats.parts).toEqual([
      { from: 1000, merged: 0, reviewed: 1 },
      { from: 2000, merged: 0, reviewed: 0 },
    ]);
    expect(stats.reviewed[0]?.at).toBe(2400);
    expect(stats.reviewed[0]?.verdict).toBe("approved");
    expect(stats.reviewed[0]?.seconds).toBe(200);
    expect(stats.now.answer_seconds).toBe(200);
    expect(stats.people).toEqual([
      { person: BEN, reviewed_yours: 0, you_reviewed: 1 },
    ]);
  });

  it("moves an answer sample to when a draft became ready", () => {
    const span: WorkSpan = { previous_from: 0, edges: [1000, 4000] };
    const other = past({
      id: "PR_draft_review",
      number: 12,
      url: "https://github.com/acme/web/pull/12",
      author: ADA,
      is_yours: false,
      state: "merged",
      opened_at: 1000,
      closed_at: 3900,
      updated_at: 3900,
      draft_changes: [
        { at: 1050, is_draft: true },
        { at: 2600, is_draft: false },
      ],
      asked_at: [1200],
      reviews: [{ author: null, state: "commented", at: 3000, comments: 0 }],
    });
    const stats = countWork([other], span);
    expect(stats.now.answer_seconds).toBe(400);
    expect(stats.reviewed[0]?.seconds).toBe(400);
  });

  it("counts duplicate pull requests from two accounts once per role", () => {
    const span: WorkSpan = { previous_from: 0, edges: [1000, 3000] };
    const mine = past({ closed_at: 2000, updated_at: 2000 });
    const stats = countWork([mine, { ...mine, id: "PR_1_account_2" }], span);
    expect(stats.now.merged).toBe(1);
    expect(stats.merged).toHaveLength(1);
  });
});
