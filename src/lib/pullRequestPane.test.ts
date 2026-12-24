import { describe, expect, it } from "vitest";

import type {
  CheckRun,
  CommentDetail,
  Event,
  EventKind,
  PullRequestDetail,
  ReviewState,
  Stats,
  StreamEntry,
  ThreadDetail,
} from "@/api/types";
import { makeTestAsk, makeTestPerson, makeTestRow } from "./testFixtures";
import { DAY, HOUR, WEEK, formatDay, formatExactTime } from "./format";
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
import {
  pullRequestStats,
  reviewVerdicts,
  type PaneStatGroups,
} from "./pullRequestStats";
import {
  buildTimeline,
  clipTimeline,
  type TimelineIconName,
} from "./pullRequestTimeline";
import type { Tone } from "./tones";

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
    approvals: 2,
    change_requests: 1,
    threads: 12,
    threads_resolved: 7,
    oldest_open_thread_at: NOW - 2 * 86_400 - 4 * 3600,
    response_seconds: 3 * 3600,
    first_review_seconds: 19 * 3600,
    first_review_by: makeTestPerson("chi"),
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

describe("pullRequestStats", () => {
  function openRow(overrides: Parameters<typeof makeTestRow>[0] = {}) {
    return makeTestRow({
      state: "open",
      status: "in_review",
      opened_at: NOW - 3 * DAY,
      ...overrides,
    });
  }

  function all(groups: PaneStatGroups) {
    return [...groups.times, ...groups.counts];
  }

  it("lists every stat with its tone, value, note and tooltip for an open pull request", () => {
    const groups = pullRequestStats(openRow(), stats(), NOW);
    expect(groups.times.map((stat) => stat.id)).toEqual([
      "age",
      "first_review",
      "answers",
      "oldest_thread",
    ]);
    expect(groups.counts.map((stat) => stat.id)).toEqual([
      "resolved",
      "comments",
      "reviews",
      "people",
    ]);
    const list = all(groups);
    expect(list[0]).toMatchObject({
      tone: "go",
      label: "Open for",
      value: "3d",
      rest: null,
      note: `opened ${formatDay(NOW - 3 * DAY, NOW)}`,
      old: false,
    });
    expect(list[0]?.tooltip).toContain(formatExactTime(NOW - 3 * DAY));
    expect(list[0]?.tooltip).toContain(formatExactTime(NOW));
    expect(list[1]).toMatchObject({
      tone: "review",
      label: "First review",
      value: "19h",
      rest: null,
      note: "by chi",
      old: false,
      tooltip: "From ready for review until chi reviewed it",
    });
    expect(list[2]).toMatchObject({
      tone: "talk",
      label: "Answers take",
      value: "3h",
      rest: null,
      note: "median, in threads",
      tooltip: "Half of the answers in threads came faster",
    });
    const oldest = NOW - 2 * DAY - 4 * HOUR;
    expect(list[3]).toMatchObject({
      tone: "review",
      label: "Oldest thread",
      value: "2d",
      rest: "4h",
      note: `open since ${formatDay(oldest, NOW)}`,
      tooltip: `Started ${formatExactTime(oldest)}`,
      old: false,
    });
    expect(list[4]).toMatchObject({
      tone: "go",
      label: "Resolved",
      value: "58",
      rest: "%",
      note: "7 of 12 threads",
      tooltip: "7 of 12 threads are resolved",
    });
    expect(list[5]).toMatchObject({
      tone: "talk",
      label: "Comments",
      value: "34",
      rest: null,
      note: "21 in threads",
      tooltip: "21 in threads, 9 in the discussion, 4 with reviews",
    });
    expect(list[6]).toMatchObject({
      tone: "review",
      label: "Reviews",
      value: "5",
      rest: null,
      note: null,
      tooltip: "2 approved, 1 requested changes, 2 commented",
    });
    expect(list[7]).toMatchObject({
      tone: "quiet",
      label: "People",
      value: "6",
      rest: null,
      note: "last active 4h ago",
      tooltip: "ben-okafor, chi, you, ada, dana-k and emeka",
    });
  });

  it("counts a merged pull request until it was merged and a closed one until it closed", () => {
    const merged = pullRequestStats(
      makeTestRow({
        state: "merged",
        status: "merged",
        opened_at: NOW - 10 * DAY,
        status_since: NOW - 5 * DAY,
      }),
      stats(),
      NOW,
    );
    expect(merged.times[0]).toMatchObject({
      tone: "merged",
      label: "Merged after",
      value: "5d",
      rest: null,
    });
    expect(merged.times[0]?.tooltip).toContain(formatExactTime(NOW - 10 * DAY));
    expect(merged.times[0]?.tooltip).toContain(formatExactTime(NOW - 5 * DAY));

    const closed = pullRequestStats(
      makeTestRow({
        state: "closed",
        status: "closed",
        opened_at: NOW - 3 * DAY,
        status_since: NOW - DAY,
      }),
      stats(),
      NOW,
    );
    expect(closed.times[0]).toMatchObject({
      tone: "stop",
      label: "Closed after",
      value: "2d",
      rest: null,
    });
  });

  it("leaves resolved out without threads and says where the comments are", () => {
    const noThreads = stats({
      threads: 0,
      threads_resolved: 0,
      thread_comments: 0,
      general_comments: 2,
      review_summaries: 1,
    });
    const groups = pullRequestStats(openRow(), noThreads, NOW);
    expect(groups.counts.map((stat) => stat.id)).not.toContain("resolved");
    const comments = all(groups).find((stat) => stat.id === "comments");
    expect(comments).toMatchObject({ value: "3", note: "none in threads" });

    const allInThreads = all(
      pullRequestStats(
        openRow(),
        stats({ thread_comments: 4, general_comments: 0, review_summaries: 0 }),
        NOW,
      ),
    );
    expect(allInThreads.find((stat) => stat.id === "comments")?.note).toBe("all in threads");
  });

  it("counts a single thread in the singular", () => {
    const groups = pullRequestStats(openRow(), stats({ threads: 1, threads_resolved: 0 }), NOW);
    expect(groups.counts.find((stat) => stat.id === "resolved")).toMatchObject({
      note: "0 of 1 thread",
      tooltip: "0 of 1 thread is resolved",
    });
  });

  it("keeps the reviews and first review tiles without any reviews", () => {
    const noReviews = stats({
      reviews: 0,
      approvals: 0,
      change_requests: 0,
      first_review_seconds: null,
      first_review_by: null,
    });
    const list = all(pullRequestStats(openRow(), noReviews, NOW));
    expect(list.find((stat) => stat.id === "first_review")).toMatchObject({
      value: "-",
      rest: null,
      note: "nobody yet",
      tooltip: "Counts from ready for review until somebody else reviews it",
    });
    expect(list.find((stat) => stat.id === "reviews")).toMatchObject({
      value: "0",
      note: null,
      tooltip: "",
    });
  });

  it("marks the oldest open thread old only from a week on", () => {
    const before = all(
      pullRequestStats(
        openRow(),
        stats({ oldest_open_thread_at: NOW - WEEK + 1 }),
        NOW,
      ),
    );
    expect(before.find((stat) => stat.id === "oldest_thread")?.old).toBe(false);
    const at = all(
      pullRequestStats(
        openRow(),
        stats({ oldest_open_thread_at: NOW - WEEK }),
        NOW,
      ),
    );
    expect(at.find((stat) => stat.id === "oldest_thread")?.old).toBe(true);
  });

  it("leaves answers and oldest thread out without a value and keeps age alone before stats load", () => {
    const loading = pullRequestStats(openRow(), null, NOW);
    expect(loading.times.map((stat) => stat.id)).toEqual(["age"]);
    expect(loading.counts).toEqual([]);
    const sparse = all(
      pullRequestStats(
        openRow(),
        stats({ response_seconds: null, oldest_open_thread_at: null }),
        NOW,
      ),
    );
    expect(sparse.map((stat) => stat.id)).not.toContain("answers");
    expect(sparse.map((stat) => stat.id)).not.toContain("oldest_thread");
  });

  it.each([
    ["a reviewer marked as you", "ada", [{ name: "ada", isYou: true }]],
    ["a reviewer with the login you marked as you", "you", [{ name: "you", isYou: true }]],
  ])("names %s as you", (_name, login, reviewers) => {
    const list = all(
      pullRequestStats(
        openRow({
          reviewers: reviewers.map((item) => ({
            reviewer: { kind: "person" as const, name: item.name, avatar_url: null },
            is_you: item.isYou,
            progress: "approved" as const,
            at: NOW - HOUR,
          })),
        }),
        stats({ first_review_by: makeTestPerson(login) }),
        NOW,
      ),
    );
    expect(list.find((stat) => stat.id === "first_review")).toMatchObject({
      note: "by you",
      tooltip: "From ready for review until you reviewed it",
    });
  });

  it("leaves the first review unnamed without a name", () => {
    const list = all(pullRequestStats(openRow(), stats({ first_review_by: null }), NOW));
    expect(list.find((stat) => stat.id === "first_review")).toMatchObject({
      note: null,
      tooltip: "From ready for review until somebody else reviewed it",
    });
  });

  it("mentions bots only in the comments tooltip", () => {
    const list = all(
      pullRequestStats(
        openRow(),
        stats({
          thread_comments: 15,
          general_comments: 6,
          review_summaries: 3,
          bot_comments: 4,
        }),
        NOW,
      ),
    );
    const comments = list.find((stat) => stat.id === "comments");
    expect(comments?.value).toBe("24");
    expect(comments?.note).toBe("15 in threads");
    expect(comments?.tooltip).toBe(
      "15 in threads, 6 in the discussion, 3 with reviews and 4 by bots",
    );
  });

  it("lists at most twelve people and counts the rest", () => {
    const participants = Array.from({ length: 15 }, (_, index) =>
      makeTestPerson(`person-${index + 1}`),
    );
    const list = all(pullRequestStats(openRow(), stats({ participants }), NOW));
    const people = list.find((stat) => stat.id === "people");
    expect(people?.value).toBe("15");
    expect(people?.tooltip).toBe(
      "person-1, person-2, person-3, person-4, person-5, person-6, person-7, person-8, person-9, person-10, person-11 and person-12 and 3 more",
    );
  });
});

describe("reviewVerdicts", () => {
  it("splits the reviews into approvals, change requests and the rest", () => {
    expect(reviewVerdicts({ reviews: 5, approvals: 2, change_requests: 1 })).toEqual({
      approved: 2,
      changesRequested: 1,
      commented: 2,
    });
    expect(reviewVerdicts({ reviews: 1, approvals: 0, change_requests: 0 })).toEqual({
      approved: 0,
      changesRequested: 0,
      commented: 1,
    });
    expect(reviewVerdicts({ reviews: 0, approvals: 0, change_requests: 0 })).toEqual({
      approved: 0,
      changesRequested: 0,
      commented: 0,
    });
    expect(reviewVerdicts({ reviews: 1, approvals: 2, change_requests: 0 }).commented).toBe(0);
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
    expect(reviewTone("approved")).toBe("go");
    expect(reviewTone("changes_requested")).toBe("stop");
    expect(reviewTone("commented")).toBe("review");
    expect(reviewTone("dismissed")).toBe("quiet");
    expect(reviewTone("unsubmitted")).toBe("quiet");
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
    expect(lines[4]?.parts[1]?.tone).toBe("go");
    expect(lines[0]?.tone).toBe("go");
    expect(lines[0]?.icon).toBe("git-pull-request");
  });

  it.each<[EventKind, Tone, TimelineIconName]>([
    ["committed", "quiet", "git-commit-horizontal"],
    ["force_pushed", "quiet", "git-commit-horizontal"],
    ["marked_ready", "go", "git-pull-request"],
    ["marked_draft", "quiet", "git-pull-request-draft"],
    ["review_requested", "review", "eye"],
    ["review_request_removed", "review", "eye"],
    ["review_dismissed", "quiet", "circle-slash"],
    ["auto_merge_enabled", "moving", "git-merge"],
    ["auto_merge_disabled", "moving", "git-merge"],
    ["queued", "moving", "git-merge"],
    ["dequeued", "moving", "git-merge"],
    ["merged", "merged", "git-merge"],
    ["closed", "stop", "git-pull-request-closed"],
    ["reopened", "go", "refresh"],
  ])("colours and icons the %s event", (kind, tone, icon) => {
    const lines = buildTimeline(
      detail({
        row: makeTestRow({ opened_at: NOW - 10_000, author: makeTestPerson("you") }),
        events: [
          event({
            kind,
            at: NOW - 5000,
            reviewer: { kind: "person", name: "chi", avatar_url: null },
          }),
        ],
      }),
    );
    const line = lines.at(-1);
    expect(line?.kind).toBe("event");
    expect(line?.tone).toBe(tone);
    expect(line?.icon).toBe(icon);
  });

  it.each<[ReviewState, Tone, TimelineIconName]>([
    ["approved", "go", "circle-check"],
    ["changes_requested", "stop", "hand"],
    ["commented", "review", "message-square"],
    ["dismissed", "quiet", "circle-slash"],
    ["unsubmitted", "quiet", "pencil"],
  ])("colours and icons a %s review", (review, tone, icon) => {
    const lines = buildTimeline(
      detail({
        row: makeTestRow({ opened_at: NOW - 10_000, author: makeTestPerson("you") }),
        stream: [
          {
            kind: "review",
            review,
            comment: comment({
              id: "r1",
              author: makeTestPerson("chi"),
              at: NOW - 4000,
              html: "",
            }),
          },
        ],
      }),
    );
    const line = lines.find((item) => item.kind === "review");
    expect(line?.tone).toBe(tone);
    expect(line?.icon).toBe(icon);
    expect(line?.parts[1]?.tone).toBe(tone);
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
