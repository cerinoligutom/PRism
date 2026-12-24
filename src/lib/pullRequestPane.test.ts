import { describe, expect, it } from "vitest";

import type {
  CheckRun,
  CommentDetail,
  Event,
  PullRequestDetail,
  Stats,
  StreamEntry,
  ThreadDetail,
} from "@/api/types";
import { makeTestAsk, makeTestPerson, makeTestRow } from "./testFixtures";
import { languageForPath } from "./highlighter";
import { excerptFromHtml, htmlToText, truncateText } from "./htmlText";
import { parsePullRequestUrl, unravelUrl } from "./links";
import {
  askAction,
  askEventText,
  checkDuration,
  groupChecks,
  groupThreads,
  isConversationAsk,
  requestedChangesText,
  reviewLabel,
  reviewTone,
  splitThreadComments,
  streamEntryForComment,
  threadLineInfo,
  threadStateText,
} from "./pullRequestAsks";
import { activitySummary, durationCells, formatDuration } from "./pullRequestStats";
import { buildTimeline, clipTimeline } from "./pullRequestTimeline";

const NOW = 1_000_000;

function comment(overrides: Partial<CommentDetail> = {}): CommentDetail {
  return {
    id: "c1",
    url: "https://github.com/acme/web/pull/1#c1",
    author: makeTestPerson("ben-okafor"),
    at: NOW - 3600,
    html: "<p>Hello <code>world</code></p>",
    is_new: false,
    ...overrides,
  };
}

function thread(overrides: Partial<ThreadDetail> = {}): ThreadDetail {
  return {
    id: "t1",
    url: "https://github.com/acme/web/pull/1#t1",
    path: "src/app.ts",
    line: 12,
    state: "open",
    is_outdated: false,
    resolved_by: null,
    ask: null,
    hunk: "+const x = 1;",
    comments: [comment()],
    ...overrides,
  };
}

function check(overrides: Partial<CheckRun> = {}): CheckRun {
  return {
    name: "test",
    workflow: "CI",
    outcome: "passed",
    started_at: NOW - 600,
    finished_at: NOW - 240,
    url: "https://github.com/acme/web/pull/1/checks",
    ...overrides,
  };
}

function event(overrides: Partial<Event> = {}): Event {
  return {
    kind: "committed",
    at: NOW - 3600,
    actor: makeTestPerson("ada"),
    reviewer: null,
    text: "First commit",
    ...overrides,
  };
}

function stats(overrides: Partial<Stats> = {}): Stats {
  return {
    thread_comments: 21,
    general_comments: 9,
    review_summaries: 4,
    bot_comments: 0,
    participants: [
      makeTestPerson("ben-okafor"),
      makeTestPerson("chi"),
      makeTestPerson("you"),
      makeTestPerson("ada"),
      makeTestPerson("dana-k"),
      makeTestPerson("emeka"),
    ],
    reviews: 5,
    threads: 12,
    threads_resolved: 7,
    oldest_open_thread_at: NOW - 2 * 86_400 - 4 * 3600,
    response_seconds: 3 * 3600,
    first_review_seconds: 19 * 3600,
    last_comment_at: NOW - 4 * 3600,
    ...overrides,
  };
}

function detail(overrides: Partial<PullRequestDetail> = {}): PullRequestDetail {
  const row = makeTestRow({ opened_at: NOW - 3 * 86_400, author: makeTestPerson("you") });
  return {
    row,
    description: "",
    threads: [],
    stream: [],
    checks: [],
    events: [],
    stats: stats(),
    fetched_at: NOW,
    ...overrides,
  };
}

describe("formatDuration", () => {
  it.each([
    [0, "0s"],
    [38, "38s"],
    [240, "4m"],
    [4 * 60 + 30, "4m 30s"],
    [3 * 3600, "3h"],
    [90 * 60, "1h 30m"],
    [2 * 86_400 + 4 * 3600, "2d 4h"],
    [2 * 86_400, "2d"],
    [6 * 86_400 + 23 * 3600, "6d 23h"],
    [7 * 86_400 + 5 * 3600, "7d"],
    [12 * 86_400 + 3600, "12d"],
    [59 * 86_400, "59d"],
    [60 * 86_400, "2mo"],
    [90 * 86_400, "3mo"],
    [365 * 86_400, "1y"],
    [2 * 365 * 86_400 - 86_400, "1y 11mo"],
    [2 * 365 * 86_400 + 7 * 30 * 86_400, "2y 7mo"],
    [5 * 365 * 86_400, "5y"],
  ])("formats %i seconds as %s", (seconds, expected) => {
    expect(formatDuration(seconds)).toBe(expected);
  });
});

describe("durationCells", () => {
  const empty = stats({
    oldest_open_thread_at: null,
    response_seconds: null,
    first_review_seconds: null,
  });

  it("has no cells when none of the three has a value", () => {
    expect(durationCells(empty, NOW)).toEqual([]);
  });

  it("lists only the cells that have a value", () => {
    const oldestOnly = durationCells(
      stats({ response_seconds: null, first_review_seconds: null }),
      NOW,
    );
    expect(oldestOnly.map((cell) => [cell.value, cell.words])).toEqual([
      ["2d 4h", "oldest open thread"],
    ]);
    const two = durationCells(stats({ first_review_seconds: null }), NOW);
    expect(two.map((cell) => cell.value)).toEqual(["2d 4h", "3h"]);
    const all = durationCells(stats(), NOW);
    expect(all.map((cell) => [cell.value, cell.words, cell.tooltip])).toEqual([
      ["2d 4h", "oldest open thread", expect.stringMatching(/^Started /)],
      ["3h", "to an answer, median", "Half of the answers in threads came faster"],
      [
        "19h",
        "to the first review",
        "From ready for review until somebody else reviewed it",
      ],
    ]);
  });

  it("turns the oldest open thread old only at a week", () => {
    const before = stats({ oldest_open_thread_at: NOW - 7 * 86_400 + 1 });
    const at = stats({ oldest_open_thread_at: NOW - 7 * 86_400 });
    expect(durationCells(before, NOW)[0]?.old).toBe(false);
    expect(durationCells(at, NOW)[0]?.old).toBe(true);
  });
});

describe("activitySummary", () => {
  it("counts comments, reviews and people and splits the tooltip", () => {
    const summary = activitySummary(stats(), NOW);
    expect(summary.line).toBe(
      "34 comments and 5 reviews by 6 people, the last one 4h ago",
    );
    expect(summary.tooltip).toBe(
      "21 in threads, 9 in the discussion, 4 with reviews",
    );
    expect(summary.participants).toHaveLength(6);
  });

  it("uses singulars and keeps the last activity wording", () => {
    const single = activitySummary(
      stats({
        thread_comments: 1,
        general_comments: 0,
        review_summaries: 0,
        reviews: 1,
        participants: [makeTestPerson("ada")],
        last_comment_at: NOW,
      }),
      NOW,
    );
    expect(single.line).toBe(
      "1 comment and 1 review by 1 person, the last one just now",
    );
  });

  it.each([
    {
      name: "comments and reviews by people",
      overrides: {
        thread_comments: 20,
        general_comments: 4,
        review_summaries: 0,
        reviews: 2,
        participants: [makeTestPerson("ada"), makeTestPerson("ben")],
        bot_comments: 0,
        last_comment_at: NOW - 4 * 3600,
      },
      line: "24 comments and 2 reviews by 2 people, the last one 4h ago",
    },
    {
      name: "one comment by one person",
      overrides: {
        thread_comments: 1,
        general_comments: 0,
        review_summaries: 0,
        reviews: 0,
        participants: [makeTestPerson("ada")],
        bot_comments: 0,
        last_comment_at: NOW - 7 * 86_400,
      },
      line: "1 comment by 1 person, the last one 1w ago",
    },
    {
      name: "reviews without comments",
      overrides: {
        thread_comments: 0,
        general_comments: 0,
        review_summaries: 0,
        reviews: 2,
        participants: [makeTestPerson("ada")],
        bot_comments: 0,
        last_comment_at: NOW - 3 * 86_400,
      },
      line: "2 reviews by 1 person, the last one 3d ago",
    },
    {
      name: "bot comments after people",
      overrides: {
        thread_comments: 60,
        general_comments: 4,
        review_summaries: 0,
        reviews: 3,
        participants: [makeTestPerson("ada"), makeTestPerson("ben")],
        bot_comments: 241,
        last_comment_at: NOW - 7 * 86_400,
      },
      line: "64 comments and 3 reviews by 2 people, the last one 1w ago, and 241 comments by bots",
    },
    {
      name: "only bots",
      overrides: {
        thread_comments: 0,
        general_comments: 0,
        review_summaries: 0,
        reviews: 0,
        participants: [],
        bot_comments: 3,
        last_comment_at: NOW - 30 * 86_400,
      },
      line: "3 comments by bots, the last one 1mo ago",
    },
    {
      name: "only a deleted account",
      overrides: {
        thread_comments: 1,
        general_comments: 0,
        review_summaries: 0,
        reviews: 0,
        participants: [],
        bot_comments: 0,
        last_comment_at: NOW - 2 * 365 * 86_400,
      },
      line: "1 comment, the last one 2y ago",
    },
  ])("writes the line for $name", ({ overrides, line }) => {
    expect(activitySummary(stats(overrides), NOW).line).toBe(line);
  });

  it("leaves out the line when there is nothing to count", () => {
    const empty = activitySummary(
      stats({
        thread_comments: 0,
        general_comments: 0,
        review_summaries: 0,
        reviews: 0,
        participants: [],
        bot_comments: 0,
        last_comment_at: null,
      }),
      NOW,
    );
    expect(empty.line).toBe("");
    expect(empty.tooltip).toBe("");
    expect(empty.participants).toEqual([]);
  });

  it("marks the bots phrase for fainter styling", () => {
    const withPeople = activitySummary(
      stats({
        thread_comments: 60,
        general_comments: 4,
        review_summaries: 0,
        reviews: 3,
        bot_comments: 241,
      }),
      NOW,
    );
    expect(withPeople.botText).toBe(", and 241 comments by bots");
    const onlyBots = activitySummary(
      stats({
        thread_comments: 0,
        general_comments: 0,
        review_summaries: 0,
        reviews: 0,
        participants: [],
        bot_comments: 3,
        last_comment_at: NOW - 30 * 86_400,
      }),
      NOW,
    );
    expect(onlyBots.botText).toBe("3 comments by bots, the last one 1mo ago");
    expect(onlyBots.line).toBe(onlyBots.botText);
  });

  it("leaves zeros out of the tooltip and drops it when it repeats the line", () => {
    const mixed = activitySummary(
      stats({
        thread_comments: 60,
        general_comments: 4,
        review_summaries: 0,
        reviews: 3,
        bot_comments: 241,
      }),
      NOW,
    );
    expect(mixed.tooltip).toBe("60 in threads, 4 in the discussion");
    const single = activitySummary(
      stats({
        thread_comments: 1,
        general_comments: 0,
        review_summaries: 0,
        reviews: 0,
      }),
      NOW,
    );
    expect(single.tooltip).toBe("");
    const onlyReviews = activitySummary(
      stats({
        thread_comments: 0,
        general_comments: 0,
        review_summaries: 2,
        reviews: 2,
      }),
      NOW,
    );
    expect(onlyReviews.tooltip).toBe("");
    expect(onlyReviews.line).toContain("2 comments and 2 reviews");
  });
});

describe("ask helpers", () => {
  it("knows which asks are conversations", () => {
    expect(isConversationAsk(makeTestAsk({ kind: "reply" }))).toBe(true);
    expect(isConversationAsk(makeTestAsk({ kind: "follow_up" }))).toBe(true);
    expect(isConversationAsk(makeTestAsk({ kind: "ready" }))).toBe(false);
    expect(isConversationAsk(makeTestAsk({ kind: "unsubmitted_review" }))).toBe(false);
  });

  it("picks the button label for each kind of ask", () => {
    const labels = [
      ["review_requested", "Review on GitHub"],
      ["review_again", "Review on GitHub"],
      ["team_review", "Review on GitHub"],
      ["unsubmitted_review", "Finish it on GitHub"],
      ["checks_failed", "See the checks"],
      ["ready", "Merge on GitHub"],
      ["changes_requested", "Open on GitHub"],
      ["conflicts", "Open on GitHub"],
      ["behind", "Open on GitHub"],
      ["blocked", "Open on GitHub"],
    ] as const;
    for (const [kind, label] of labels) {
      expect(askAction(makeTestAsk({ kind })).label).toBe(label);
    }
    expect(askAction(makeTestAsk({ kind: "checks_failed" })).kind).toBe("checks");
  });

  it("says what happened in a conversation", () => {
    expect(askEventText(makeTestAsk({ kind: "reply", at: NOW - 4 * 3600 }), NOW)).toBe(
      "Replied 4h ago",
    );
    expect(askEventText(makeTestAsk({ kind: "mention", at: NOW - 6 * 3600 }), NOW)).toBe(
      "Mentioned you 6h ago",
    );
    expect(askEventText(makeTestAsk({ kind: "comment", at: NOW - 9 * 3600 }), NOW)).toBe(
      "Commented 9h ago",
    );
  });

  it("labels and colours reviews", () => {
    expect(reviewLabel("approved")).toBe("approved");
    expect(reviewLabel("changes_requested")).toBe("requested changes");
    expect(reviewLabel("commented")).toBe("commented");
    expect(reviewLabel("dismissed")).toBe("dismissed");
    expect(reviewTone("approved")).toBe("approved");
    expect(reviewTone("changes_requested")).toBe("changes");
    expect(reviewTone("commented")).toBe("open");
    expect(reviewTone("dismissed")).toBe("draft");
  });
});

describe("thread comments and lines", () => {
  it("folds the middle comments when there are more than five", () => {
    const five = Array.from({ length: 5 }, (_, index) => comment({ id: `c${index}` }));
    const fiveSplit = splitThreadComments(five);
    expect(fiveSplit.hiddenCount).toBe(0);
    expect(fiveSplit.head).toHaveLength(5);

    const eight = Array.from({ length: 8 }, (_, index) => comment({ id: `c${index}` }));
    const split = splitThreadComments(eight);
    expect(split.hiddenCount).toBe(4);
    expect(split.head.map((item) => item.id)).toEqual(["c0"]);
    expect(split.middle.map((item) => item.id)).toEqual(["c1", "c2", "c3", "c4"]);
    expect(split.tail.map((item) => item.id)).toEqual(["c5", "c6", "c7"]);
  });

  it("builds a thread line from the last comment", () => {
    const line = threadLineInfo(
      thread({
        path: "src/app.ts",
        line: 12,
        comments: [
          comment({ id: "a", author: makeTestPerson("ada"), at: NOW - 7200 }),
          comment({
            id: "b",
            author: makeTestPerson("ben-okafor"),
            at: NOW - 3600,
            html: "<p>Last <b>word</b></p>",
          }),
        ],
      }),
      NOW,
    );
    expect(line.pathLine).toBe("src/app.ts:12");
    expect(line.excerpt).toBe("Last word");
    expect(line.author?.login).toBe("ben-okafor");
    expect(line.commentCount).toBe(2);
    expect(line.time).toBe("1h");
  });

  it("separates open and resolved threads and leaves needs-you ones out", () => {
    const groups = groupThreads([
      thread({ id: "a", state: "needs_you" }),
      thread({ id: "b", state: "open" }),
      thread({ id: "c", state: "resolved" }),
      thread({ id: "d", state: "open" }),
    ]);
    expect(groups.open.map((item) => item.id)).toEqual(["b", "d"]);
    expect(groups.resolved.map((item) => item.id)).toEqual(["c"]);
    expect(threadStateText(thread({ state: "open" }))).toBe("Open");
    expect(
      threadStateText(
        thread({ state: "resolved", resolved_by: makeTestPerson("you") }),
      ),
    ).toBe("Resolved by you");
  });
});

describe("checks", () => {
  it("groups failed first, then running, then passed and keeps order", () => {
    const groups = groupChecks(
      [
        check({ name: "a", outcome: "passed" }),
        check({ name: "b", outcome: "failed" }),
        check({ name: "c", outcome: "running", finished_at: null }),
        check({ name: "d", outcome: "cancelled" }),
        check({ name: "e", outcome: "queued", started_at: null, finished_at: null }),
        check({ name: "f", outcome: "neutral" }),
      ],
      NOW,
    );
    expect(groups.failed.map((view) => view.check.name)).toEqual(["b", "d"]);
    expect(groups.running.map((view) => view.check.name)).toEqual(["c", "e"]);
    expect(groups.passed.map((view) => view.check.name)).toEqual(["a", "f"]);
    expect(groups.failed[0]?.label).toBe("CI / b");
    expect(groups.failed[0]?.duration).toBe("6m");
    expect(groups.running[0]?.duration).toBe("10m");
    expect(groups.running[1]?.duration).toBeNull();
    expect(groups.passed[0]?.duration).toBe("6m");
  });

  it("uses the workflow when present and formats running time to now", () => {
    const running = check({
      name: "build",
      workflow: null,
      outcome: "running",
      started_at: NOW - 120,
      finished_at: null,
    });
    expect(checkDuration(running, NOW)).toBe("2m");
    expect(running.workflow).toBeNull();
  });
});

describe("stream lookups", () => {
  const entry = (id: string, review: StreamEntry["review"] = null): StreamEntry => ({
    kind: review === null ? "comment" : "review",
    review,
    comment: comment({ id, author: makeTestPerson("farah-h") }),
  });

  it("finds a comment and the whole requested-changes text", () => {
    const stream = [entry("c1"), entry("r1", "changes_requested"), entry("r2", "approved")];
    expect(streamEntryForComment(stream, "c1")?.comment.id).toBe("c1");
    expect(streamEntryForComment(stream, "missing")).toBeNull();
    expect(streamEntryForComment(stream, null)).toBeNull();
    const ask = makeTestAsk({
      kind: "changes_requested",
      person: makeTestPerson("farah-h"),
    });
    expect(requestedChangesText(stream, ask)?.id).toBe("r1");
    expect(requestedChangesText(stream, makeTestAsk({ kind: "ready" }))).toBeNull();
  });
});

describe("parsePullRequestUrl", () => {
  it.each([
    ["https://github.com/acme/web/pull/482", { owner: "acme", repo: "web", number: 482 }],
    [
      "https://github.com/acme/web/pull/482/files",
      { owner: "acme", repo: "web", number: 482 },
    ],
    [
      "https://github.com/acme/web/pull/482#issuecomment-1",
      { owner: "acme", repo: "web", number: 482 },
    ],
    [
      "https://github.com/acme/web/pull/482?w=1",
      { owner: "acme", repo: "web", number: 482 },
    ],
  ])("reads %s", (href, expected) => {
    expect(parsePullRequestUrl(href)).toEqual(expected);
  });

  it.each([
    "http://github.com/acme/web/pull/482",
    "https://gitlab.com/acme/web/pull/482",
    "https://github.com/acme/web/issues/482",
    "https://github.com/acme/web/pull/abc",
    "https://github.com/acme/web/pull/0",
    "https://github.com/%E0%A4%A/x/pull/1",
    "not a url",
  ])("ignores %s", (href) => {
    expect(parsePullRequestUrl(href)).toBeNull();
  });
});

describe("unravelUrl", () => {
  it("builds the matching Unravel address", () => {
    expect(unravelUrl({ owner: "acme", repo: "web", number: 482 })).toBe(
      "https://www.unravel.sh/acme/web/pull/482",
    );
  });
});

describe("html text helpers", () => {
  it("strips tags and decodes entities", () => {
    expect(htmlToText("<p>Hello <b>world</b> &amp; friends</p>")).toBe(
      "Hello world & friends",
    );
    expect(truncateText("abcdef", 4)).toBe("abc...");
    expect(excerptFromHtml("<p>one two three</p>", 8)).toBe("one two...");
  });
});

describe("timeline", () => {
  it("groups commits in a row and keeps events and reviews oldest first", () => {
    const base = detail({
      row: makeTestRow({
        opened_at: NOW - 10_000,
        author: makeTestPerson("you"),
      }),
      events: [
        event({ at: NOW - 9000, actor: makeTestPerson("ada"), text: "One" }),
        event({ at: NOW - 8000, actor: makeTestPerson("ada"), text: "Two" }),
        event({ at: NOW - 7000, actor: makeTestPerson("ada"), text: "Three" }),
        event({ at: NOW - 6000, actor: makeTestPerson("ben-okafor"), text: "Other" }),
        event({
          at: NOW - 5000,
          kind: "review_requested",
          actor: makeTestPerson("you"),
          reviewer: { kind: "person", name: "farah-h", avatar_url: null },
          text: null,
        }),
      ],
      stream: [
        {
          kind: "review",
          review: "approved",
          comment: comment({
            id: "r1",
            author: makeTestPerson("chi"),
            at: NOW - 4000,
            html: "<p>LGTM</p>",
          }),
        },
      ],
    });
    const lines = buildTimeline(base);
    expect(lines.map((line) => line.label)).toEqual([
      "Opened by you",
      "3 commits by ada",
      "Other",
      "you asked farah-h",
      "chi approved",
    ]);
    expect(lines[1]?.commits?.map((item) => item.text)).toEqual(["One", "Two", "Three"]);
    expect(lines[4]?.review).toBe("approved");
    expect(lines[4]?.parts[1]?.tone).toBe("approved");
  });

  it("keeps one commit as its message and describes other events", () => {
    const base = detail({
      row: makeTestRow({ opened_at: NOW - 5000, author: null }),
      events: [
        event({ at: NOW - 4000, text: "Keep the cursor in the batch" }),
        event({ at: NOW - 3000, kind: "merged", actor: makeTestPerson("you"), text: null }),
        event({ at: NOW - 2000, kind: "marked_draft", actor: null, text: null }),
      ],
    });
    expect(buildTimeline(base).map((line) => line.label)).toEqual([
      "Opened",
      "Keep the cursor in the batch",
      "you merged it",
      "Converted it to a draft",
    ]);
  });

  it("folds repeated force pushes, reviews and review requests", () => {
    const pushes = Array.from({ length: 12 }, (_, index) =>
      event({
        kind: "force_pushed",
        at: NOW - 9000 + index,
        actor: makeTestPerson("ada"),
        text: null,
      }),
    );
    const requested = ["ben", "chi", "dana", "emeka", "farah"].map((name, index) =>
      event({
        kind: "review_requested",
        at: NOW - 8000 + index,
        actor: makeTestPerson("you"),
        reviewer: { kind: "person", name, avatar_url: null },
        text: null,
      }),
    );
    const reviews = [0, 1, 2].map((index) => ({
      kind: "review" as const,
      review: "commented" as const,
      comment: comment({
        id: `bot-review-${index}`,
        author: makeTestPerson("renovate", true),
        at: NOW - 7000 + index,
      }),
    }));
    const lines = buildTimeline(
      detail({
        row: makeTestRow({ opened_at: NOW - 20_000, author: null }),
        events: [...pushes, ...requested],
        stream: reviews,
      }),
    );
    expect(lines.map((line) => line.label)).toEqual([
      "Opened",
      "ada force-pushed 12 times",
      "you asked ben, chi and 3 more",
      "renovate commented 3 times",
    ]);
    expect(lines[1]?.at).toBe(NOW - 9000 + 11);
    expect(lines[2]?.at).toBe(NOW - 8000 + 4);
    expect(lines[3]?.at).toBe(NOW - 7000 + 2);
  });

  it("hides all but the last fifteen lines behind Show earlier", () => {
    const events = Array.from({ length: 24 }, (_, index) =>
      event({
        at: NOW - 10_000 + index,
        kind: "committed",
        actor: makeTestPerson(`user${index}`),
        text: `Commit ${index}`,
      }),
    );
    const lines = buildTimeline(
      detail({
        row: makeTestRow({ opened_at: NOW - 20_000, author: null }),
        events,
      }),
    );
    expect(lines).toHaveLength(25);
    const clipped = clipTimeline(lines, false);
    expect(clipped.hidden).toBe(10);
    expect(clipped.visible).toHaveLength(15);
    expect(clipped.visible[0]?.label).toBe("Commit 9");
    expect(clipTimeline(lines, true)).toEqual({ visible: lines, hidden: 0 });
  });
});

describe("languageForPath", () => {
  it("maps known file extensions and ignores unknown ones", () => {
    expect(languageForPath("src-tauri/src/sync/worker.rs")).toBe("rust");
    expect(languageForPath("src/components/Footer.vue")).toBe("vue");
    expect(languageForPath("README")).toBeNull();
    expect(languageForPath("file.unknown")).toBeNull();
  });
});
