import { describe, expect, it } from "vitest";

import type { Ask } from "@/api/types";
import {
  askLine,
  isConversationKind,
  joinNames,
  segmentsText,
  strong,
  text,
  waitingLine,
  WAITING_EMPTY_TEXT,
} from "./asks";
import { makeTestAsk, makeTestPerson, makeTestWaiting } from "./testFixtures";

const NOW = 1_000_000;
const ctx = { now: NOW, baseBranch: "main" };

function line(overrides: Partial<Ask>) {
  return askLine(makeTestAsk(overrides), ctx);
}

describe("askLine conversations", () => {
  it("mentions in a thread with the short path and full path tooltip", () => {
    const result = line({
      kind: "mention",
      person: makeTestPerson("ben-okafor"),
      at: NOW - 4 * 3600,
      thread: "t1",
      comment: "c1",
      path: "src/sync/worker.rs",
      line: 142,
      excerpt: "Can you check this?",
    });
    expect(result.icon).toBe("at-sign");
    expect(result.person?.login).toBe("ben-okafor");
    expect(result.segments).toContainEqual({ kind: "strong", text: "ben-okafor" });
    expect(result.segments).toContainEqual({
      kind: "code",
      text: "worker.rs:142",
      title: "src/sync/worker.rs:142",
    });
    expect(result.label).toContain("ben-okafor mentioned you in worker.rs:142");
    expect(result.label).toContain("Can you check this?");
    expect(result.time).toBe("4h");
  });

  it("mentions in the description without a thread or comment", () => {
    const result = line({ kind: "mention", thread: null, comment: null });
    expect(result.label).toBe("ben-okafor mentioned you in the description");
  });

  it("mentions in a general comment without a thread", () => {
    const result = line({ kind: "mention", thread: null, comment: "c1", excerpt: "Hi" });
    expect(result.label).toBe('ben-okafor mentioned you "Hi"');
  });

  it("uses a deleted account when a conversation has no person", () => {
    const result = line({ kind: "reply", person: null });
    expect(result.person).toBeNull();
    expect(result.label).toBe("A deleted account replied");
  });

  it("lists the place for replies and threads", () => {
    expect(
      line({
        kind: "reply",
        thread: "t1",
        path: "src/worker.rs",
        line: 12,
        excerpt: "Done",
      }).label,
    ).toBe('ben-okafor replied in worker.rs:12 "Done"');
    expect(
      line({
        kind: "thread",
        thread: "t1",
        path: "src/worker.rs",
        line: 12,
        excerpt: "Nit",
      }).label,
    ).toBe('ben-okafor commented on worker.rs:12 "Nit"');
  });

  it("comments without a place for comment and follow_up", () => {
    expect(line({ kind: "comment", excerpt: "Hello" }).label).toBe(
      'ben-okafor commented "Hello"',
    );
    expect(line({ kind: "follow_up", excerpt: "Hello" }).label).toBe(
      'ben-okafor commented "Hello"',
    );
  });

  it("adds a comment count when count is over one", () => {
    const result = line({ kind: "mention", thread: "t1", comment: "c1", count: 3 });
    expect(result.countLabel).toBe("3 comments");
    expect(result.label).toBe("ben-okafor mentioned you, 3 comments");
    expect(line({ kind: "mention", count: 1 }).countLabel).toBeNull();
  });
});

describe("askLine reviews and checks", () => {
  it("handles review requests with and without a person", () => {
    expect(line({ kind: "review_requested" }).label).toBe(
      "ben-okafor asked you to review",
    );
    expect(line({ kind: "review_requested" }).icon).toBe("eye");
    expect(line({ kind: "review_requested", person: null }).label).toBe(
      "You were asked to review",
    );
  });

  it("handles review again with commits or nothing pushed", () => {
    const commits = line({ kind: "review_again", count: 3 });
    expect(commits.label).toContain("3 commits since your review");
    expect(commits.icon).toBe("eye");
    const none = line({ kind: "review_again", count: 0 });
    expect(none.label).toContain("nothing was pushed since your review");
  });

  it("handles unsubmitted reviews without a person or avatar", () => {
    const result = line({ kind: "unsubmitted_review", person: makeTestPerson("ada") });
    expect(result.icon).toBe("pencil");
    expect(result.person).toBeNull();
    expect(result.label).toBe("You haven't submitted your review");
  });

  it("handles team review requests with names", () => {
    const result = line({ kind: "team_review", names: ["acme/platform"] });
    expect(result.icon).toBe("users");
    expect(result.label).toBe("ben-okafor asked acme/platform to review");
  });

  it("shows who asked when a team was asked to review", () => {
    const team = line({ kind: "team_review", person: null, names: ["acme/platform"] });
    expect(team.label).toBe("acme/platform was asked to review");
    expect(team.segments).toEqual([
      { kind: "strong", text: "acme/platform" },
      { kind: "text", text: "was asked to review" },
    ]);

    const unnamed = line({ kind: "team_review", person: null, names: [] });
    expect(unnamed.label).toBe("Your team was asked to review");
    expect(unnamed.segments).toEqual([
      { kind: "strong", text: "Your team was asked to review" },
    ]);
  });

  it("handles changes requested with an excerpt and commits since", () => {
    const result = line({
      kind: "changes_requested",
      excerpt: "Please fix this",
      count: 3,
    });
    expect(result.label).toBe(
      'ben-okafor requested changes "Please fix this", and "3 commits since"',
    );
    expect(result.icon).toBe("hand");
  });

  it("handles failed checks with names and danger tone", () => {
    const result = line({
      kind: "checks_failed",
      person: null,
      count: 2,
      names: ["integration (postgres)", "lint"],
    });
    expect(result.icon).toBe("circle-x");
    expect(result.tone).toBe("danger");
    expect(result.person).toBeNull();
    expect(result.segments[0]).toEqual({ kind: "strong", text: "2 checks failed" });
    expect(result.label).toContain("integration (postgres), lint");
  });

  it("uses the base branch for conflicts and behind", () => {
    const conflicts = line({ kind: "conflicts" });
    expect(conflicts.icon).toBe("triangle-alert");
    expect(conflicts.tone).toBe("danger");
    expect(conflicts.label).toBe("Conflicts with main");
    expect(line({ kind: "conflicts", person: null }).label).toBe("Conflicts with main");
    const behind = line({ kind: "behind" });
    expect(behind.icon).toBe("arrow-down-to-line");
    expect(behind.label).toBe("Out of date with main");
    const unknown = askLine(makeTestAsk({ kind: "conflicts" }), { now: NOW });
    expect(unknown.label).toBe("Conflicts with the base branch");
    expect(unknown.segments).toEqual([
      { kind: "strong", text: "Conflicts with" },
      { kind: "text", text: "the base branch" },
    ]);
    expect(
      askLine(makeTestAsk({ kind: "behind" }), { now: NOW }).segments,
    ).toEqual([
      { kind: "strong", text: "Out of date with" },
      { kind: "text", text: "the base branch" },
    ]);
  });

  it("handles blocked branches with open thread counts", () => {
    const plural = line({ kind: "blocked", count: 2 });
    expect(plural.icon).toBe("lock");
    expect(plural.label).toBe('A branch rule blocks the merge "2 threads are still open"');
    expect(line({ kind: "blocked", count: 1 }).label).toContain("1 thread is still open");
  });

  it("handles ready to merge with and without approvers", () => {
    const approved = line({
      kind: "ready",
      person: makeTestPerson("ada"),
      names: ["ada", "ben-okafor"],
      excerpt: "Nice",
    });
    expect(approved.icon).toBe("circle-check");
    expect(approved.tone).toBe("success");
    expect(approved.label).toBe('Approved by ada and ben-okafor "Nice"');
    const noApproval = line({ kind: "ready", names: [], person: null });
    expect(noApproval.label).toBe('Ready to merge "no approval needed"');
  });
});

describe("joinNames", () => {
  it("joins with and for two or more", () => {
    expect(joinNames([])).toBe("");
    expect(joinNames(["ada"])).toBe("ada");
    expect(joinNames(["ada", "ben"])).toBe("ada and ben");
    expect(joinNames(["ada", "ben", "chi"])).toBe("ada, ben and chi");
  });
});

describe("segmentsText", () => {
  it("joins segment texts with spaces and nothing else", () => {
    expect(segmentsText([text("All"), strong("12"), text("passed")])).toBe("All 12 passed");
    expect(segmentsText([])).toBe("");
    expect(segmentsText([text('a "quoted" pair'), strong("2")])).toBe('a "quoted" pair 2');
  });
});

describe("isConversationKind", () => {
  it("knows which asks can be marked as done", () => {
    for (const kind of ["mention", "reply", "thread", "comment", "follow_up"] as const) {
      expect(isConversationKind(kind)).toBe(true);
    }
    for (const kind of ["ready", "checks_failed", "review_requested"] as const) {
      expect(isConversationKind(kind)).toBe(false);
    }
  });
});

describe("waitingLine", () => {
  it("names reviewers and when they were asked", () => {
    const result = waitingLine(
      makeTestWaiting({
        kind: "review",
        since: NOW - 86_400,
        reviewers: [
          { kind: "person", name: "emeka", avatar_url: null },
          { kind: "team", name: "acme/platform", avatar_url: null },
        ],
      }),
      { now: NOW },
    );
    expect(result.icon).toBe("hourglass");
    expect(result.label).toBe("Waiting for emeka and acme/platform, asked 1d ago");
  });

  it("says needs another approval without reviewers", () => {
    expect(waitingLine(makeTestWaiting({ kind: "review" }), { now: NOW }).label).toBe(
      "Needs another approval",
    );
  });

  it.each([
    ["nobody_asked", "Nobody was asked to review it yet"],
    ["auto_merge", "Merges by itself once everything passes"],
    ["maintainer", "A maintainer has to merge it"],
  ] as const)("describes %s", (kind, expected) => {
    expect(waitingLine(makeTestWaiting({ kind }), { now: NOW }).label).toBe(expected);
  });

  it("describes checks, queue position and author waiting", () => {
    expect(
      waitingLine(makeTestWaiting({ kind: "checks", done: 12, total: 30 }), { now: NOW })
        .label,
    ).toBe("12 of 30 checks finished");
    expect(
      waitingLine(makeTestWaiting({ kind: "queue", done: 2 }), { now: NOW }).label,
    ).toBe("Number 2 in the merge queue");
    expect(
      waitingLine(makeTestWaiting({ kind: "author" }), { now: NOW, author: "ada" }).label,
    ).toBe("Waiting for ada to act on your review");
    expect(waitingLine(makeTestWaiting({ kind: "author" }), { now: NOW }).label).toBe(
      "Waiting for the author to act on your review",
    );
  });

  it("keeps the empty waiting text", () => {
    expect(WAITING_EMPTY_TEXT).toBe("GitHub is still working out whether it can be merged");
  });
});
