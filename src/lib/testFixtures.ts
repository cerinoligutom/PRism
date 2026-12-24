import type { Ask, Person, ReviewerKind, ReviewerProgress, ReviewerState, Row, Section, Status } from "@/api/types";

export function makeTestPerson(login: string, isBot = false): Person {
  return { login, avatar_url: null, is_bot: isBot };
}

export function makeTestAsk(overrides: Partial<Ask> = {}): Ask {
  return {
    key: "ask-1",
    kind: "mention",
    person: makeTestPerson("ben-okafor"),
    at: 940_000,
    is_new: false,
    thread: null,
    comment: null,
    path: null,
    line: null,
    excerpt: null,
    count: 1,
    names: [],
    url: "https://github.com/acme/web/pull/1#ask",
    ...overrides,
  };
}

export function makeTestRow(overrides: Partial<Row> = {}): Row {
  const now = 1_000_000;
  return {
    key: { account_id: 1, id: "PR_1" },
    owner: "acme",
    repo: "web",
    number: 1,
    url: "https://github.com/acme/web/pull/1",
    title: "Fix the thing",
    author: makeTestPerson("ada"),
    is_yours: false,
    section: "needs_review" as Section,
    asks: [],
    is_new: false,
    waiting: [],
    state: "open",
    status: "in_review" as Status,
    status_since: now - 3600,
    lists: {
      authored: false,
      review_requested: true,
      assigned: false,
      involved: true,
      tracked: false,
    },
    reviewers: [
      {
        reviewer: { kind: "person", name: "ada", avatar_url: null },
        is_you: false,
        progress: "pending",
        at: now - 3600,
      },
    ],
    threads: { needs_you: 0, open: 0, resolved: 0 },
    checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
    has_conflicts: false,
    auto_merge: false,
    queue: null,
    stack: null,
    labels: [],
    assignees: [],
    base_branch: "main",
    head_branch: "feature",
    additions: 0,
    deletions: 0,
    changed_files: 1,
    comments: 0,
    opened_at: now - 7200,
    updated_at: now - 3600,
    closed_at: null,
    archived_at: null,
    is_duplicate: false,
    ...overrides,
  };
}

export function makeTestWaiting(overrides: Partial<Row["waiting"][number]> = {}) {
  return {
    kind: "review" as const,
    since: null,
    reviewers: [],
    done: 0,
    total: 0,
    ...overrides,
  };
}

export function makeTestReviewerState(
  name: string,
  progress: ReviewerProgress,
  options: { isYou?: boolean; kind?: ReviewerKind; at?: number | null } = {},
): ReviewerState {
  return {
    reviewer: { kind: options.kind ?? "person", name, avatar_url: null },
    is_you: options.isYou ?? false,
    progress,
    at: options.at === undefined ? 1_000_000 - 3600 : options.at,
  };
}
