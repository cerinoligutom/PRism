import type {
  Ask,
  CheckCounts,
  CheckState,
  Person,
  ReviewerKind,
  ReviewerProgress,
  ReviewerState,
  Row,
  Stats,
  ThreadCounts,
} from "@/api/types";
import { DAY, HOUR, MINUTE } from "./format";
import type { StandingKind } from "./signals";

const person = (login: string, isBot = false): Person => ({
  login,
  avatar_url: null,
  is_bot: isBot,
});

const YOU = person("you");
const ADA = person("ada");
const BEN = person("ben-okafor");
const CHI = person("chi");
const DANA = person("dana-k");
const EMEKA = person("emeka");
const FARAH = person("farah-h");

const PASSED_CHECKS = { state: "passed", total: 12, passed: 12, failed: 0, running: 0 } as const;

export function sampleReviewer(
  name: string,
  progress: ReviewerProgress,
  options: { isYou?: boolean; kind?: ReviewerKind; at?: number | null } = {},
): ReviewerState {
  return {
    reviewer: { kind: options.kind ?? "person", name, avatar_url: null },
    is_you: options.isYou ?? false,
    progress,
    at: options.at ?? null,
  };
}

export function sampleReviewerFace(progress: ReviewerProgress): ReviewerState {
  switch (progress) {
    case "approved":
      return sampleReviewer("dana-k", "approved");
    case "changes_requested":
      return sampleReviewer("ben-okafor", "changes_requested");
    case "commented":
      return sampleReviewer("chi", "commented");
    case "pending":
    case "dismissed":
      return sampleReviewer("farah-h", progress);
  }
}

export function sampleTeamFace(): ReviewerState {
  return sampleReviewer("acme/platform", "pending", { kind: "team" });
}

export function sampleYouFace(): ReviewerState {
  return sampleReviewer("you", "approved", { isYou: true });
}

export function sampleThreads(): ThreadCounts {
  return { needs_you: 3, open: 2, resolved: 7 };
}

export function sampleChecks(state: CheckState): CheckCounts {
  switch (state) {
    case "passed":
      return { state, total: 12, passed: 12, failed: 0, running: 0 };
    case "running":
      return { state, total: 14, passed: 8, failed: 0, running: 6 };
    case "failed":
      return { state, total: 12, passed: 10, failed: 2, running: 0 };
    case "none":
      return { state, total: 0, passed: 0, failed: 0, running: 0 };
  }
}

type AskInput = Pick<
  Ask,
  "key" | "kind" | "person" | "at" | "is_new" | "thread" | "comment" | "path" | "line" | "excerpt"
> &
  Partial<Pick<Ask, "count" | "names" | "url">>;

function makeAsk(input: AskInput): Ask {
  return {
    count: 1,
    names: [],
    url: `https://github.com/acme/web/pull/482#ask-${input.key}`,
    ...input,
  };
}

function sampleAsks(now: number): Ask[] {
  return [
    makeAsk({
      key: "reply-ben-okafor",
      kind: "reply",
      person: BEN,
      at: now - 4 * HOUR,
      is_new: true,
      thread: "thread-ben",
      comment: "comment-ben",
      path: "src/sync/worker.rs",
      line: 142,
      excerpt:
        "That works for the first page, but what happens when the batch is retried after a 502?",
    }),
    makeAsk({
      key: "mention-chi",
      kind: "mention",
      person: CHI,
      at: now - 6 * HOUR,
      is_new: true,
      thread: "thread-chi",
      comment: "comment-chi",
      path: "src/sync/scheduler.rs",
      line: 88,
      excerpt: "@you can you confirm that the interval is also used while backing off?",
    }),
  ];
}

/** A complete sample row, with every time relative to `now`. */
export function sampleRow(now: number): Row {
  return {
    key: { account_id: 1, id: "PR_kwDO_sample_482" },
    owner: "acme",
    repo: "web",
    number: 482,
    url: "https://github.com/acme/web/pull/482",
    title: "Cache GraphQL answers by cursor pair",
    author: YOU,
    is_yours: true,
    section: "needs_action",
    asks: sampleAsks(now),
    is_new: true,
    waiting: [],
    state: "open",
    status: "changes_requested",
    status_since: now - 4 * HOUR,
    lists: {
      authored: true,
      review_requested: false,
      assigned: false,
      involved: true,
      tracked: true,
    },
    reviewers: [
      sampleReviewer("ben-okafor", "changes_requested", { at: now - 4 * HOUR }),
      sampleReviewer("chi", "commented", { at: now - 6 * HOUR }),
      sampleReviewer("farah-h", "pending", { at: now - 3 * DAY }),
    ],
    threads: { needs_you: 3, open: 2, resolved: 7 },
    checks: { ...PASSED_CHECKS },
    has_conflicts: false,
    auto_merge: false,
    queue: null,
    stack: null,
    labels: [{ name: "performance", color: "8b5cf6" }],
    assignees: [],
    base_branch: "main",
    head_branch: "perf/cache-pairs",
    additions: 847,
    deletions: 203,
    changed_files: 12,
    comments: 24,
    opened_at: now - 3 * DAY,
    updated_at: now - 4 * HOUR,
    closed_at: null,
    archived_at: null,
    is_duplicate: false,
  };
}

function conflictsAsk(now: number): Ask {
  return makeAsk({
    key: "conflicts",
    kind: "conflicts",
    person: null,
    at: now - DAY,
    is_new: false,
    thread: null,
    comment: null,
    path: null,
    line: null,
    excerpt: null,
  });
}

function readyAsk(now: number): Ask {
  return makeAsk({
    key: "ready",
    kind: "ready",
    person: ADA,
    at: now - 35 * MINUTE,
    is_new: false,
    thread: null,
    comment: null,
    path: null,
    line: null,
    excerpt: null,
    names: ["ada", "chi"],
  });
}

/** The labels of the sample row, each standing in its own kind. */
export function sampleStandings(now: number): Record<StandingKind, Partial<Row>> {
  return {
    draft: { status: "draft", status_since: now - 2 * DAY },
    ready_for_review: {
      status: "in_review",
      status_since: now - 5 * HOUR,
      reviewers: [
        sampleReviewer("farah-h", "pending", { at: now - 5 * HOUR }),
        sampleReviewer("ada", "pending", { at: now - 5 * HOUR }),
      ],
    },
    in_review: { status: "in_review", status_since: now - 2 * HOUR },
    changes_requested: { status: "changes_requested", status_since: now - 4 * HOUR },
    conflicts: { has_conflicts: true, asks: [conflictsAsk(now)] },
    approved: {
      status: "approved",
      status_since: now - 2 * HOUR,
      has_conflicts: false,
      asks: [],
      waiting: [],
      checks: { ...PASSED_CHECKS },
    },
    ready_to_merge: {
      status: "in_review",
      status_since: now - 2 * HOUR,
      has_conflicts: false,
      asks: [readyAsk(now)],
      waiting: [],
      checks: { ...PASSED_CHECKS },
    },
    queued: {
      state: "open",
      status: "queued",
      status_since: now - 6 * MINUTE,
      queue: { position: 2, entered_at: now - 6 * MINUTE, estimated_seconds: null },
    },
    merged: {
      state: "merged",
      status: "merged",
      status_since: now - 3 * HOUR,
      closed_at: now - 3 * HOUR,
    },
    closed: {
      state: "closed",
      status: "closed",
      status_since: now - DAY,
      closed_at: now - DAY,
    },
  };
}

export function sampleStandingRow(kind: StandingKind, now: number): Row {
  return { ...sampleRow(now), ...sampleStandings(now)[kind] };
}

/** The stats of the sample row, with a value for every stat. */
export function sampleStats(now: number): Stats {
  return {
    thread_comments: 15,
    general_comments: 6,
    review_summaries: 3,
    bot_comments: 2,
    participants: [CHI, BEN, ADA, DANA, EMEKA, FARAH],
    reviews: 2,
    approvals: 0,
    change_requests: 1,
    threads: 12,
    threads_resolved: 7,
    oldest_open_thread_at: now - (2 * DAY + 4 * HOUR),
    response_seconds: 2 * HOUR,
    first_review_seconds: 2 * DAY + 18 * HOUR,
    first_review_by: CHI,
    last_comment_at: now - 4 * HOUR,
  };
}
