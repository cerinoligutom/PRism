import type {
  Ask,
  AskKind,
  CheckCounts,
  Label,
  Lists,
  Person,
  PullRequestKey,
  QueuePosition,
  ReviewerState,
  Row,
  Section,
  StackPosition,
  State,
  Status,
  ThreadCounts,
  Waiting,
} from "../types";
import { PEOPLE, reviewerOf, reviewerState, TEAM_ACME, person } from "./people";

export const MINUTE = 60;
export const HOUR = 60 * MINUTE;
export const DAY = 24 * HOUR;

export interface AskSeed {
  kind: AskKind;
  key?: string;
  person?: Person | null;
  at: number;
  isNew?: boolean;
  thread?: string | null;
  comment?: string | null;
  path?: string | null;
  line?: number | null;
  excerpt?: string | null;
  count?: number;
  names?: string[];
  url?: string;
}

export interface RowSeed {
  id: string;
  accountId?: number;
  owner: string;
  repo: string;
  number: number;
  title: string;
  author: Person | null;
  isYours?: boolean;
  section: Section | null;
  asks?: AskSeed[];
  waiting?: Waiting[];
  state?: State;
  status: Status;
  statusSince: number;
  updatedAt: number;
  openedAt?: number;
  closedAt?: number | null;
  archivedAt?: number | null;
  threads?: Partial<ThreadCounts>;
  reviewers?: ReviewerState[];
  checks?: Partial<CheckCounts>;
  hasConflicts?: boolean;
  autoMerge?: boolean;
  queue?: QueuePosition | null;
  stack?: StackPosition | null;
  labels?: Label[];
  assignees?: Person[];
  baseBranch?: string;
  headBranch?: string;
  additions?: number;
  deletions?: number;
  changedFiles?: number;
  comments?: number;
  lists?: Partial<Lists>;
  isNew?: boolean;
  isDuplicate?: boolean;
}

export interface RowUrls {
  readonly url: string;
  readonly key: PullRequestKey;
}

export function rowKey(accountId: number, id: string): PullRequestKey {
  return { account_id: accountId, id };
}

export function makeAsk(seed: AskSeed, urls: RowUrls, index: number): Ask {
  const key = seed.key ?? `${seed.kind}:${index}`;
  return {
    key,
    kind: seed.kind,
    person: seed.person ?? null,
    at: seed.at,
    is_new: seed.isNew === true,
    thread: seed.thread ?? null,
    comment: seed.comment ?? null,
    path: seed.path ?? null,
    line: seed.line ?? null,
    excerpt: seed.excerpt ?? null,
    count: seed.count ?? 1,
    names: seed.names ?? [],
    url: seed.url ?? `${urls.url}#ask-${key}`,
  };
}

function makeThreads(threads: Partial<ThreadCounts> | undefined): ThreadCounts {
  return {
    needs_you: threads?.needs_you ?? 0,
    open: threads?.open ?? 0,
    resolved: threads?.resolved ?? 0,
  };
}

function makeChecks(checks: Partial<CheckCounts> | undefined): CheckCounts {
  return {
    state: checks?.state ?? "none",
    total: checks?.total ?? 0,
    passed: checks?.passed ?? 0,
    failed: checks?.failed ?? 0,
    running: checks?.running ?? 0,
  };
}

function makeLists(seed: RowSeed): Lists {
  const yours = seed.isYours === true;
  return {
    authored: seed.lists?.authored ?? yours,
    review_requested: seed.lists?.review_requested ?? false,
    assigned: seed.lists?.assigned ?? false,
    involved: seed.lists?.involved ?? true,
    tracked: seed.lists?.tracked ?? false,
  };
}

export function makeRow(seed: RowSeed): Row {
  const url = `https://github.com/${seed.owner}/${seed.repo}/pull/${seed.number}`;
  const key = rowKey(seed.accountId ?? 1, seed.id);
  const urls: RowUrls = { url, key };
  const asks = (seed.asks ?? []).map((ask, index) => makeAsk(ask, urls, index));
  const isNew = seed.isNew === true || asks.some((ask) => ask.is_new);
  return {
    key,
    owner: seed.owner,
    repo: seed.repo,
    number: seed.number,
    url,
    title: seed.title,
    author: seed.author,
    is_yours: seed.isYours === true,
    section: seed.section,
    asks,
    is_new: isNew,
    waiting: seed.waiting ?? [],
    state: seed.state ?? "open",
    status: seed.status,
    status_since: seed.statusSince,
    lists: makeLists(seed),
    reviewers: seed.reviewers ?? [],
    threads: makeThreads(seed.threads),
    checks: makeChecks(seed.checks),
    has_conflicts: seed.hasConflicts === true,
    auto_merge: seed.autoMerge === true,
    queue: seed.queue ?? null,
    stack: seed.stack ?? null,
    labels: seed.labels ?? [],
    assignees: seed.assignees ?? [],
    base_branch: seed.baseBranch ?? "main",
    head_branch: seed.headBranch ?? "feature",
    additions: seed.additions ?? 0,
    deletions: seed.deletions ?? 0,
    changed_files: seed.changedFiles ?? 1,
    comments: seed.comments ?? 0,
    opened_at: seed.openedAt ?? seed.updatedAt,
    updated_at: seed.updatedAt,
    closed_at: seed.closedAt ?? null,
    archived_at: seed.archivedAt ?? null,
    is_duplicate: seed.isDuplicate === true,
  };
}

const PERFORMANCE: Label = { name: "performance", color: "a371f7" };
const BACKEND: Label = { name: "backend", color: "1f6feb" };
const DEPENDENCIES: Label = { name: "dependencies", color: "d29922" };
const DOCS: Label = { name: "docs", color: "3fb950" };
const FRONTEND: Label = { name: "frontend", color: "1f6feb" };

function replyRows(now: number, accountId: number): RowSeed[] {
  return [
    {
      id: "PR_kwDO_mock_482",
      accountId,
      owner: "acme",
      repo: "web",
      number: 482,
      title: "Cache GraphQL answers by cursor pair",
      author: PEOPLE.you,
      isYours: true,
      section: "needs_reply",
      state: "open",
      status: "changes_requested",
      statusSince: now - 4 * HOUR,
      updatedAt: now - 4 * HOUR,
      openedAt: now - 3 * DAY,
      additions: 847,
      deletions: 203,
      changedFiles: 12,
      comments: 12,
      threads: { needs_you: 3, open: 2, resolved: 7 },
      reviewers: [
        reviewerState(reviewerOf("ben-okafor"), "changes_requested", now - 4 * HOUR),
        reviewerState(reviewerOf("chi"), "commented", now - 6 * HOUR),
        reviewerState(reviewerOf("farah-h"), "pending", now - 3 * DAY),
      ],
      checks: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
      labels: [PERFORMANCE],
      headBranch: "perf/cache-pairs",
      asks: [
        {
          kind: "reply",
          person: PEOPLE.ben,
          at: now - 4 * HOUR,
          isNew: true,
          thread: "thread-worker",
          comment: "comment-retry",
          path: "src-tauri/src/sync/worker.rs",
          line: 142,
          excerpt:
            "That works for the first page, but what happens to the cursor when the batch is retried after a 502?",
        },
        {
          kind: "mention",
          person: PEOPLE.chi,
          at: now - 6 * HOUR,
          isNew: true,
          thread: "thread-scheduler",
          comment: "comment-interval",
          path: "src-tauri/src/sync/scheduler.rs",
          line: 88,
          excerpt: "@you can you confirm that the interval is also used while backing off?",
        },
        {
          kind: "thread",
          person: PEOPLE.ben,
          at: now - 22 * HOUR,
          thread: "thread-nit",
          comment: "comment-page",
          path: "src-tauri/src/sync/worker.rs",
          line: 20,
          excerpt: "Small nit: rename cursor to next_cursor.",
        },
      ],
    },
    {
      id: "PR_kwDO_mock_97",
      accountId,
      owner: "acme",
      repo: "dashboard",
      number: 97,
      title: "Show the build time in the footer",
      author: PEOPLE.ada,
      section: "needs_reply",
      state: "open",
      status: "approved",
      statusSince: now - 2 * HOUR,
      updatedAt: now - DAY,
      openedAt: now - DAY,
      additions: 34,
      deletions: 6,
      changedFiles: 2,
      comments: 3,
      threads: { needs_you: 1, open: 0, resolved: 2 },
      reviewers: [
        reviewerState(reviewerOf("you"), "approved", now - 2 * HOUR, true),
        reviewerState(reviewerOf("dana-k"), "approved", now - 5 * HOUR),
      ],
      checks: { state: "running", total: 14, passed: 8, failed: 0, running: 6 },
      asks: [
        {
          kind: "reply",
          person: PEOPLE.ada,
          at: now - DAY,
          thread: "thread-footer",
          comment: "comment-utc",
          path: "src/components/Footer.vue",
          line: 31,
          excerpt:
            "I'd rather keep UTC here, since support reads these out over the phone. Fine with you?",
        },
        {
          kind: "follow_up",
          person: PEOPLE.chi,
          at: now - 20 * HOUR,
          comment: "comment-follow",
          excerpt: "Happy to take the next part if you're busy.",
        },
      ],
      lists: { review_requested: true },
    },
  ];
}

function reviewRows(now: number, accountId: number): RowSeed[] {
  return [
    {
      id: "PR_kwDO_mock_1204",
      accountId,
      owner: "acme",
      repo: "api",
      number: 1204,
      title: "Retry failed webhooks with a growing pause",
      author: PEOPLE.emeka,
      section: "needs_review",
      state: "open",
      status: "in_review",
      statusSince: now - 5 * HOUR,
      updatedAt: now - 5 * HOUR,
      openedAt: now - 5 * HOUR,
      additions: 412,
      deletions: 38,
      changedFiles: 7,
      comments: 2,
      threads: { needs_you: 0, open: 1, resolved: 0 },
      reviewers: [
        reviewerState(reviewerOf("you"), "pending", now - 5 * HOUR, true),
        reviewerState(reviewerOf("ada"), "commented", now - 4 * HOUR),
      ],
      checks: { state: "passed", total: 31, passed: 31, failed: 0, running: 0 },
      labels: [BACKEND],
      headBranch: "webhooks/retry-pause",
      asks: [
        {
          kind: "review_requested",
          person: PEOPLE.emeka,
          at: now - 5 * HOUR,
          isNew: true,
          excerpt: "Could you look at the backoff maths?",
        },
      ],
      lists: { review_requested: true },
    },
    {
      id: "PR_kwDO_mock_471",
      accountId,
      owner: "acme",
      repo: "web",
      number: 471,
      title: "Move the settings page to the new form components",
      author: PEOPLE.dana,
      section: "needs_review",
      state: "open",
      status: "in_review",
      statusSince: now - DAY,
      updatedAt: now - DAY,
      openedAt: now - 6 * DAY,
      additions: 1290,
      deletions: 1022,
      changedFiles: 18,
      comments: 6,
      threads: { needs_you: 0, open: 0, resolved: 9 },
      reviewers: [
        reviewerState(reviewerOf("you"), "pending", now - DAY, true),
        reviewerState(reviewerOf("ben-okafor"), "approved", now - 2 * DAY),
      ],
      checks: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
      labels: [FRONTEND],
      headBranch: "settings/form-components",
      asks: [
        {
          kind: "review_again",
          person: PEOPLE.dana,
          at: now - DAY,
          count: 3,
        },
      ],
      lists: { review_requested: true },
    },
    {
      id: "PR_kwDO_mock_213",
      accountId,
      owner: "acme",
      repo: "docs",
      number: 213,
      title: "Update the release checklist",
      author: PEOPLE.dana,
      section: "needs_review",
      state: "open",
      status: "in_review",
      statusSince: now - 3 * HOUR,
      updatedAt: now - 3 * HOUR,
      openedAt: now - 2 * DAY,
      additions: 48,
      deletions: 12,
      changedFiles: 2,
      reviewers: [reviewerState(reviewerOf("you"), "pending", now - 2 * DAY, true)],
      checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
      labels: [DOCS],
      headBranch: "docs/release-checklist",
      asks: [
        {
          kind: "unsubmitted_review",
          at: now - 3 * HOUR,
          path: "docs/release.md",
          line: 14,
        },
      ],
      lists: { review_requested: true },
    },
    {
      id: "PR_kwDO_mock_500",
      accountId,
      owner: "acme",
      repo: "web",
      number: 500,
      title: "Use the shared table component in reports",
      author: PEOPLE.dana,
      section: "team_review",
      state: "open",
      status: "in_review",
      statusSince: now - 2 * HOUR,
      updatedAt: now - 2 * HOUR,
      openedAt: now - 2 * DAY,
      additions: 310,
      deletions: 140,
      changedFiles: 9,
      reviewers: [reviewerState(TEAM_ACME, "pending", now - 2 * HOUR)],
      checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
      asks: [
        {
          kind: "team_review",
          person: PEOPLE.dana,
          at: now - 2 * HOUR,
          isNew: true,
          names: ["acme/platform"],
        },
      ],
      lists: { review_requested: true },
    },
  ];
}

function actionRows(now: number, accountId: number): RowSeed[] {
  return [
    {
      id: "PR_kwDO_mock_1188",
      accountId,
      owner: "acme",
      repo: "api",
      number: 1188,
      title: "Read the feature flags once at startup",
      author: PEOPLE.you,
      isYours: true,
      section: "needs_action",
      state: "open",
      status: "changes_requested",
      statusSince: now - HOUR,
      updatedAt: now - HOUR,
      openedAt: now - 2 * DAY,
      additions: 96,
      deletions: 41,
      changedFiles: 4,
      comments: 5,
      threads: { needs_you: 0, open: 2, resolved: 1 },
      reviewers: [
        reviewerState(reviewerOf("farah-h"), "changes_requested", now - HOUR),
        reviewerState(reviewerOf("emeka"), "approved", now - DAY),
      ],
      checks: { state: "failed", total: 31, passed: 29, failed: 2, running: 0 },
      labels: [BACKEND],
      headBranch: "flags/read-once",
      asks: [
        {
          kind: "checks_failed",
          at: now - 38 * MINUTE,
          isNew: true,
          count: 2,
          names: ["integration (postgres)", "lint"],
        },
        {
          kind: "changes_requested",
          person: PEOPLE.farah,
          at: now - HOUR,
          excerpt:
            "The flags are read before the config is validated, so a typo turns everything off.",
          count: 0,
        },
      ],
    },
    {
      id: "PR_kwDO_mock_455",
      accountId,
      owner: "acme",
      repo: "web",
      number: 455,
      title: "Upgrade the date picker",
      author: PEOPLE.you,
      isYours: true,
      section: "needs_action",
      state: "open",
      status: "approved",
      statusSince: now - 3 * DAY,
      updatedAt: now - 2 * DAY,
      openedAt: now - 9 * DAY,
      additions: 18,
      deletions: 22,
      changedFiles: 3,
      comments: 1,
      threads: { needs_you: 0, open: 0, resolved: 0 },
      reviewers: [reviewerState(reviewerOf("chi"), "approved", now - 3 * DAY)],
      checks: { state: "passed", total: 12, passed: 12, failed: 0, running: 0 },
      hasConflicts: true,
      labels: [DEPENDENCIES],
      headBranch: "deps/date-picker",
      asks: [
        {
          kind: "conflicts",
          at: now - 2 * DAY,
          count: 0,
        },
      ],
    },
    {
      id: "PR_kwDO_mock_1192",
      accountId,
      owner: "acme",
      repo: "api",
      number: 1192,
      title: "Tighten the config parser",
      author: PEOPLE.you,
      isYours: true,
      section: "needs_action",
      state: "open",
      status: "in_review",
      statusSince: now - 2 * DAY,
      updatedAt: now - 8 * HOUR,
      openedAt: now - 4 * DAY,
      additions: 120,
      deletions: 30,
      changedFiles: 5,
      comments: 2,
      threads: { needs_you: 0, open: 2, resolved: 0 },
      reviewers: [reviewerState(reviewerOf("emeka"), "approved", now - DAY)],
      checks: { state: "passed", total: 8, passed: 8, failed: 0, running: 0 },
      labels: [BACKEND],
      headBranch: "config/strict-parse",
      asks: [
        { kind: "behind", at: now - 8 * HOUR, count: 0 },
        { kind: "blocked", at: now - 7 * HOUR, count: 2 },
      ],
    },
    {
      id: "PR_kwDO_mock_456",
      accountId,
      owner: "acme",
      repo: "web",
      number: 456,
      title: "Bump the lint rules to the new release",
      author: PEOPLE.you,
      isYours: true,
      section: "needs_action",
      state: "open",
      status: "changes_requested",
      statusSince: now - 3 * HOUR,
      updatedAt: now - 3 * HOUR,
      openedAt: now - 2 * DAY,
      additions: 14,
      deletions: 8,
      changedFiles: 2,
      comments: 1,
      reviewers: [
        reviewerState(reviewerOf("emeka"), "changes_requested", now - 3 * HOUR),
      ],
      checks: { state: "failed", total: 12, passed: 11, failed: 1, running: 0 },
      labels: [DEPENDENCIES],
      headBranch: "deps/lint-rules",
      asks: [
        {
          kind: "checks_failed",
          at: now - 3 * HOUR,
          count: 1,
          names: ["lint"],
        },
        {
          kind: "changes_requested",
          person: PEOPLE.emeka,
          at: now - 3 * HOUR,
          count: 0,
          excerpt: "Please use the shared config.",
        },
      ],
    },
    {
      id: "PR_kwDO_mock_1195",
      accountId,
      owner: "acme",
      repo: "api",
      number: 1195,
      title: "Cache the repository list",
      author: PEOPLE.you,
      isYours: true,
      section: "needs_reply",
      state: "open",
      status: "in_review",
      statusSince: now - 2 * HOUR,
      updatedAt: now - 2 * HOUR,
      openedAt: now - DAY,
      additions: 64,
      deletions: 12,
      changedFiles: 2,
      comments: 1,
      threads: { needs_you: 0, open: 0, resolved: 0 },
      reviewers: [reviewerState(reviewerOf("chi"), "pending", now - 2 * HOUR)],
      checks: { state: "passed", total: 9, passed: 9, failed: 0, running: 0 },
      labels: [BACKEND],
      headBranch: "repos/cache-list",
      asks: [
        {
          kind: "comment",
          person: PEOPLE.chi,
          at: now - 2 * HOUR,
          comment: "comment-1195",
          excerpt: "Does this invalidate when a repository is tracked?",
        },
      ],
    },
    {
      id: "PR_kwDO_mock_472",
      accountId,
      owner: "acme",
      repo: "web",
      number: 472,
      title: "Tidy up the empty states",
      author: PEOPLE.emeka,
      section: "needs_reply",
      state: "open",
      status: "in_review",
      statusSince: now - 5 * HOUR,
      updatedAt: now - 5 * HOUR,
      openedAt: now - 3 * DAY,
      additions: 90,
      deletions: 55,
      changedFiles: 4,
      comments: 4,
      threads: { needs_you: 0, open: 0, resolved: 0 },
      reviewers: [reviewerState(reviewerOf("you"), "commented", now - 3 * DAY, true)],
      checks: { state: "passed", total: 10, passed: 10, failed: 0, running: 0 },
      labels: [FRONTEND],
      headBranch: "ui/empty-states",
      asks: [
        {
          kind: "follow_up",
          person: PEOPLE.chi,
          at: now - 5 * HOUR,
          comment: "comment-472",
          excerpt: "Happy to take this next week if it helps.",
        },
      ],
      lists: { involved: true },
    },
  ];
}

function readyRows(now: number, accountId: number): RowSeed[] {
  return [
    {
      id: "PR_kwDO_mock_101",
      accountId,
      owner: "acme",
      repo: "dashboard",
      number: 101,
      title: "Remember the column widths",
      author: PEOPLE.you,
      isYours: true,
      section: "ready_to_merge",
      state: "open",
      status: "approved",
      statusSince: now - 20 * MINUTE,
      updatedAt: now - 20 * MINUTE,
      openedAt: now - 8 * HOUR,
      additions: 58,
      deletions: 12,
      changedFiles: 3,
      comments: 3,
      threads: { needs_you: 0, open: 0, resolved: 3 },
      reviewers: [
        reviewerState(reviewerOf("ada"), "approved", now - 30 * MINUTE),
        reviewerState(reviewerOf("ben-okafor"), "approved", now - 2 * HOUR),
      ],
      checks: { state: "passed", total: 14, passed: 14, failed: 0, running: 0 },
      labels: [FRONTEND],
      headBranch: "table/column-widths",
      asks: [
        {
          kind: "ready",
          person: PEOPLE.ada,
          at: now - 20 * MINUTE,
          isNew: true,
          names: ["ada", "ben-okafor"],
          excerpt: "Nice. One nit in the test name, feel free to ignore it.",
        },
      ],
    },
  ];
}

function waitingRows(now: number, accountId: number): RowSeed[] {
  const longRepo = "a-repository-name-that-is-exactly-sixty-characters-long-0001";
  return [
    {
      id: "PR_kwDO_mock_66",
      accountId,
      owner: "acme",
      repo: "importer",
      number: 66,
      title:
        "Split the import into its own worker so that large files don't block the queue for everybody else",
      author: PEOPLE.you,
      isYours: true,
      section: "waiting",
      state: "open",
      status: "in_review",
      statusSince: now - DAY,
      updatedAt: now - DAY,
      openedAt: now - DAY,
      additions: 640,
      deletions: 88,
      changedFiles: 11,
      threads: { needs_you: 0, open: 0, resolved: 0 },
      reviewers: [
        reviewerState(reviewerOf("emeka"), "pending", now - DAY),
        reviewerState(TEAM_ACME, "pending", now - DAY),
      ],
      checks: { state: "running", total: 30, passed: 12, failed: 0, running: 18 },
      labels: [BACKEND],
      headBranch: "import/background-worker",
      waiting: [
        {
          kind: "review",
          since: now - DAY,
          reviewers: [reviewerOf("emeka"), TEAM_ACME],
          done: 0,
          total: 0,
        },
        { kind: "checks", since: null, reviewers: [], done: 12, total: 30 },
      ],
    },
    {
      id: "PR_kwDO_mock_212",
      accountId,
      owner: "acme",
      repo: "docs",
      number: 212,
      title: "Document the retry rules",
      author: PEOPLE.you,
      isYours: true,
      section: "waiting",
      state: "open",
      status: "in_review",
      statusSince: now - 4 * DAY,
      updatedAt: now - 4 * DAY,
      openedAt: now - 4 * DAY,
      additions: 120,
      deletions: 0,
      changedFiles: 2,
      reviewers: [],
      checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
      labels: [DOCS],
      headBranch: "docs/retry-rules",
      waiting: [{ kind: "nobody_asked", since: null, reviewers: [], done: 0, total: 0 }],
    },
    {
      id: "PR_kwDO_mock_102",
      accountId,
      owner: "acme",
      repo: "dashboard",
      number: 102,
      title: "Add the dark theme to the email preview",
      author: PEOPLE.you,
      isYours: true,
      section: "waiting",
      state: "open",
      status: "in_review",
      statusSince: now - 3 * DAY,
      updatedAt: now - 3 * DAY,
      openedAt: now - 5 * DAY,
      additions: 75,
      deletions: 20,
      changedFiles: 4,
      reviewers: [reviewerState(reviewerOf("ada"), "approved", now - 2 * DAY)],
      checks: { state: "running", total: 12, passed: 9, failed: 0, running: 3 },
      autoMerge: true,
      headBranch: "email/dark-theme",
      waiting: [{ kind: "auto_merge", since: null, reviewers: [], done: 0, total: 0 }],
    },
    {
      id: "PR_kwDO_mock_473",
      accountId,
      owner: "acme",
      repo: "web",
      number: 473,
      title: "Use the new dialog component in account settings",
      author: PEOPLE.you,
      isYours: true,
      section: "waiting",
      state: "open",
      status: "approved",
      statusSince: now - 6 * HOUR,
      updatedAt: now - 6 * HOUR,
      openedAt: now - 2 * DAY,
      additions: 140,
      deletions: 98,
      changedFiles: 5,
      comments: 2,
      reviewers: [reviewerState(reviewerOf("ben-okafor"), "approved", now - 6 * HOUR)],
      checks: { state: "passed", total: 9, passed: 9, failed: 0, running: 0 },
      labels: [FRONTEND],
      headBranch: "settings/dialog",
      waiting: [{ kind: "maintainer", since: null, reviewers: [], done: 0, total: 0 }],
    },
    {
      id: "PR_kwDO_mock_1190",
      accountId,
      owner: "acme",
      repo: "api",
      number: 1190,
      title: "Release v2.4.0",
      author: PEOPLE.you,
      isYours: true,
      section: "merging",
      state: "open",
      status: "queued",
      statusSince: now - 30 * MINUTE,
      updatedAt: now - 15 * MINUTE,
      openedAt: now - 3 * DAY,
      additions: 12,
      deletions: 4,
      changedFiles: 2,
      reviewers: [reviewerState(reviewerOf("emeka"), "approved", now - DAY)],
      checks: { state: "passed", total: 10, passed: 10, failed: 0, running: 0 },
      queue: {
        position: 2,
        entered_at: now - 30 * MINUTE,
        estimated_seconds: 600,
      },
      headBranch: "release/v2.4.0",
      waiting: [{ kind: "queue", since: now - 30 * MINUTE, reviewers: [], done: 2, total: 0 }],
    },
    {
      id: "PR_kwDO_mock_long",
      accountId,
      owner: "acme",
      repo: longRepo,
      number: 9001,
      title:
        "A very long pull request title that keeps going to check that nothing overflows the row or the detail pane when the window is narrow",
      author: person("a-really-long-github-username-that-keeps-going-and-going"),
      isYours: true,
      section: "waiting",
      state: "open",
      status: "in_review",
      statusSince: now - 2 * DAY,
      updatedAt: now - 2 * DAY,
      openedAt: now - 2 * DAY,
      additions: 1,
      deletions: 1,
      changedFiles: 1,
      reviewers: [],
      checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
      headBranch: "overflow/very-long-branch-name",
      waiting: [{ kind: "nobody_asked", since: null, reviewers: [], done: 0, total: 0 }],
      lists: { tracked: true },
    },
    ...olderWaitingRows(now, accountId),
  ];
}

function olderWaitingRows(now: number, accountId: number): RowSeed[] {
  const titles = [
    "Move the cache warm-up into the scheduler",
    "Tidy up the error messages in the importer",
    "Add a health check for the sync workers",
  ];
  return titles.map((title, index) => ({
    id: `PR_kwDO_mock_old_${index}`,
    accountId,
    owner: "acme",
    repo: index % 2 === 0 ? "importer" : "api",
    number: 300 + index,
    title,
    author: PEOPLE.you,
    isYours: true,
    section: "waiting" as const,
    state: "open" as const,
    status: "in_review" as const,
    statusSince: now - (32 + index * 3) * DAY,
    updatedAt: now - (32 + index * 3) * DAY,
    openedAt: now - (40 + index * 3) * DAY,
    additions: 20 + index * 10,
    deletions: 5 + index * 3,
    changedFiles: index + 1,
    reviewers: [],
    checks: { state: "none" as const, total: 0, passed: 0, failed: 0, running: 0 },
    headBranch: `chore/older-change-${index + 1}`,
    waiting: [{ kind: "nobody_asked" as const, since: null, reviewers: [], done: 0, total: 0 }],
  }));
}

function draftAndOpenInvolvedRows(now: number, accountId: number): RowSeed[] {
  return [
    {
      id: "PR_kwDO_mock_1210",
      accountId,
      owner: "acme",
      repo: "api",
      number: 1210,
      title: "Try out streaming responses",
      author: PEOPLE.you,
      isYours: true,
      section: "drafts",
      state: "open",
      status: "draft",
      statusSince: now - 40 * MINUTE,
      updatedAt: now - 40 * MINUTE,
      openedAt: now - 40 * MINUTE,
      additions: 203,
      deletions: 9,
      changedFiles: 6,
      reviewers: [],
      checks: { state: "failed", total: 31, passed: 3, failed: 28, running: 0 },
      labels: [BACKEND],
      headBranch: "streaming/spike",
    },
    {
      id: "PR_kwDO_mock_1205",
      accountId,
      owner: "acme",
      repo: "api",
      number: 1205,
      title: "Rewrite the rate limiter",
      author: PEOPLE.emeka,
      section: null,
      state: "open",
      status: "in_review",
      statusSince: now - 2 * DAY,
      updatedAt: now - 2 * DAY,
      openedAt: now - 3 * DAY,
      additions: 220,
      deletions: 90,
      changedFiles: 3,
      reviewers: [reviewerState(reviewerOf("you"), "commented", now - 2 * DAY, true)],
      checks: { state: "passed", total: 7, passed: 7, failed: 0, running: 0 },
      labels: [BACKEND],
      headBranch: "limiter/rewrite",
      waiting: [{ kind: "author", since: now - 2 * DAY, reviewers: [], done: 0, total: 0 }],
      lists: { review_requested: false, involved: true },
    },
    {
      id: "PR_kwDO_mock_480",
      accountId,
      owner: "acme",
      repo: "web",
      number: 480,
      title: "Simplify the auth guard",
      author: PEOPLE.ada,
      section: null,
      state: "open",
      status: "in_review",
      statusSince: now - 4 * DAY,
      updatedAt: now - 4 * DAY,
      openedAt: now - 7 * DAY,
      additions: 44,
      deletions: 70,
      changedFiles: 2,
      reviewers: [reviewerState(reviewerOf("you"), "changes_requested", now - 4 * DAY, true)],
      checks: { state: "passed", total: 6, passed: 6, failed: 0, running: 0 },
      labels: [FRONTEND],
      headBranch: "auth/guard",
      waiting: [
        {
          kind: "author",
          since: now - 4 * DAY,
          reviewers: [reviewerOf("ada")],
          done: 0,
          total: 0,
        },
      ],
      lists: { review_requested: true, involved: true },
    },
  ];
}

export function defaultArchiveRows(now: number, accountId: number): Row[] {
  const seeds: RowSeed[] = [    {
      archivedAt: now - 2 * DAY,
      id: "PR_kwDO_mock_450",
      accountId,
      owner: "acme",
      repo: "web",
      number: 450,
      title: "Add the release notes script",
      author: PEOPLE.you,
      isYours: true,
      section: null,
      state: "merged",
      status: "merged",
      statusSince: now - 5 * DAY,
      updatedAt: now - 5 * DAY,
      openedAt: now - 8 * DAY,
      closedAt: now - 5 * DAY,
      additions: 82,
      deletions: 10,
      changedFiles: 3,
      reviewers: [reviewerState(reviewerOf("chi"), "approved", now - 6 * DAY)],
      checks: { state: "passed", total: 8, passed: 8, failed: 0, running: 0 },
      labels: [DOCS],
      headBranch: "release/notes-script",
      lists: { authored: true, involved: true },
    },
    {
      archivedAt: now - DAY,
      id: "PR_kwDO_mock_1150",
      accountId,
      owner: "acme",
      repo: "api",
      number: 1150,
      title: "Drop the legacy webhook routes",
      author: PEOPLE.you,
      isYours: true,
      section: null,
      state: "closed",
      status: "closed",
      statusSince: now - 4 * DAY,
      updatedAt: now - 4 * DAY,
      openedAt: now - 9 * DAY,
      closedAt: now - 4 * DAY,
      additions: 0,
      deletions: 310,
      changedFiles: 8,
      reviewers: [],
      checks: { state: "none", total: 0, passed: 0, failed: 0, running: 0 },
      headBranch: "webhooks/remove-legacy",
      lists: { authored: true, involved: true },
    },
  ];
  return seeds.map((seed) => makeRow(seed));
}

export function defaultRows(now: number, accountId: number): Row[] {
  const seeds: RowSeed[] = [
    ...replyRows(now, accountId),
    ...reviewRows(now, accountId),
    ...actionRows(now, accountId),
    ...readyRows(now, accountId),
    ...waitingRows(now, accountId),
    ...draftAndOpenInvolvedRows(now, accountId),
  ];
  return seeds.map((seed) => makeRow(seed));
}

export function plainRowBase(
  now: number,
  accountId: number,
  index: number,
): RowSeed {
  const sections: Section[] = [
    "needs_reply",
    "needs_review",
    "needs_action",
    "ready_to_merge",
    "team_review",
    "waiting",
    "drafts",
    "merging",
  ];
  const statuses: Status[] = [
    "in_review",
    "changes_requested",
    "approved",
    "draft",
    "queued",
    "in_review",
    "in_review",
    "approved",
  ];
  const section = sections[index % sections.length] ?? "waiting";
  const status = statuses[index % statuses.length] ?? "in_review";
  const owner = "acme";
  const repo = ["web", "api", "dashboard", "docs", "importer"][index % 5] ?? "web";
  const author = [PEOPLE.you, PEOPLE.ada, PEOPLE.ben, PEOPLE.chi, PEOPLE.dana][index % 5] ?? PEOPLE.you;
  return {
    id: `PR_many_${index}`,
    accountId,
    owner,
    repo,
    number: 1000 + index,
    title: `Refactor part ${index + 1} of the ${repo} pipeline`,
    author,
    isYours: author.login === "you",
    section,
    state: "open",
    status,
    statusSince: now - (index + 1) * 3 * HOUR,
    updatedAt: now - (index % 29) * DAY - (index % 24) * HOUR,
    openedAt: now - (index + 2) * DAY,
    additions: index * 7,
    deletions: index * 3,
    changedFiles: (index % 12) + 1,
    comments: index % 9,
    threads: {
      needs_you: section === "needs_reply" ? 1 : 0,
      open: index % 4,
      resolved: index % 6,
    },
    checks: {
      state: index % 4 === 0 ? "failed" : index % 3 === 0 ? "running" : index % 5 === 4 ? "none" : "passed",
      total: index % 4 === 4 ? 0 : 12,
      passed: index % 4 === 0 ? 10 : 12,
      failed: index % 4 === 0 ? 2 : 0,
      running: index % 3 === 0 ? 4 : 0,
    },
    headBranch: `feature/part-${index + 1}`,
    labels: index % 3 === 0 ? [BACKEND] : [],
  };
}
