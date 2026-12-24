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

interface RowUrls {
  readonly url: string;
  readonly key: PullRequestKey;
}

function rowKey(accountId: number, id: string): PullRequestKey {
  return { account_id: accountId, id };
}

function makeAsk(seed: AskSeed, urls: RowUrls, index: number): Ask {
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
