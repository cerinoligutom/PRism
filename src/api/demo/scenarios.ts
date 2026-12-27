import type {
  Account,
  AskKind,
  AtLogin,
  PullRequestKey,
  Repository,
  Row,
  Section,
  Settings,
  Signals,
  SyncProblem,
  SyncStatus,
  View,
} from "../types";
import { SECTION_ORDER } from "@/lib/sections";
import { person, PEOPLE, reviewerOf, reviewerState, TEAM_ACME } from "./people";
import { DAY, HOUR, makeRow, type AskSeed, type RowSeed } from "./rowBuilder";
import { defaultArchiveRows, defaultRows, plainRowBase } from "./rows";

export type ScenarioName =
  | "default"
  | "empty"
  | "quiet"
  | "new"
  | "first-sync"
  | "offline"
  | "signed-out"
  | "limited"
  | "two-accounts"
  | "many"
  | "outage"
  | "keychain"
  | "unexpected"
  | "unreadable";

const SCENARIOS: readonly ScenarioName[] = [
  "default",
  "empty",
  "quiet",
  "new",
  "first-sync",
  "offline",
  "signed-out",
  "limited",
  "two-accounts",
  "many",
  "outage",
  "keychain",
  "unexpected",
  "unreadable",
];

export function parseScenario(value: string | null | undefined): ScenarioName {
  if (value === null || value === undefined) return "default";
  return SCENARIOS.find((scenario) => scenario === value) ?? "default";
}

export interface DemoState {
  readonly scenario: ScenarioName;
  now: number;
  revision: number;
  accounts: Account[];
  repositories: Repository[];
  rows: Row[];
  archived: Row[];
  settings: Settings;
  atLogin: AtLogin;
  statuses: SyncStatus[];
  unseen: Set<string>;
  seen: Set<string>;
  nextAccountId: number;
  pendingOpen: { pull_request: PullRequestKey; ask: string | null } | null;
}

const SIGNALS: Signals = {
  conversations: true,
  reviews: true,
  team_reviews: false,
  changes_requested: true,
  problems: true,
  ready: true,
};

const DEFAULT_VIEWS: View[] = [
  {
    id: "failing-on-web",
    name: "Failing on web",
    list: "all",
    query: "is:failing repo:web",
    group: "none",
    sort: "updated",
  },
  {
    id: "waiting-over-a-week",
    name: "Waiting over a week",
    list: "all",
    query: "is:stale",
    group: "none",
    sort: "updated",
  },
];

export function defaultSettings(): Settings {
  return {
    sections: SECTION_ORDER.map((section) => ({ section, visible: true })),
    recent_days: 30,
    signals: { ...SIGNALS },
    notifications: true,
    views: DEFAULT_VIEWS.map((view) => ({ ...view })),
    archive_after_days: 30,
    sync_seconds: 60,
    check_for_updates: false,
    tray_icon: true,
    tray_menu: {
      layout: "folded",
      full_rows: false,
      row_end: "place",
      limit: 15,
    },
    told_it_keeps_running: false,
    last_seen_version: null,
  };
}

function shorten(text: string): string {
  return Array.from(text).slice(0, 500).join("");
}

/** The same bounds `Settings::checked` applies in the Rust core. */
export function checkedSettings(candidate: Settings): Settings {
  const sections: Settings["sections"] = [];
  for (const setting of candidate.sections) {
    if (!sections.some((kept) => kept.section === setting.section)) {
      sections.push({ ...setting });
    }
  }
  for (const section of SECTION_ORDER) {
    if (!sections.some((kept) => kept.section === section)) {
      sections.push({ section, visible: true });
    }
  }
  const views = candidate.views.slice(0, 50).map((view) => ({
    ...view,
    name: shorten(view.name),
    query: shorten(view.query),
  }));
  const syncSeconds =
    candidate.sync_seconds === 0
      ? 0
      : Math.min(3600, Math.max(30, candidate.sync_seconds));
  return {
    ...candidate,
    sections,
    recent_days: Math.min(365, Math.max(0, candidate.recent_days)),
    signals: { ...candidate.signals },
    views,
    archive_after_days: Math.min(365, Math.max(0, candidate.archive_after_days)),
    sync_seconds: syncSeconds,
  };
}

export function signalsInclude(signals: Signals, kind: AskKind): boolean {
  switch (kind) {
    case "mention":
    case "reply":
    case "thread":
    case "comment":
    case "follow_up":
      return signals.conversations;
    case "review_requested":
    case "review_again":
    case "unsubmitted_review":
      return signals.reviews;
    case "team_review":
      return signals.team_reviews;
    case "changes_requested":
      return signals.changes_requested;
    case "checks_failed":
    case "conflicts":
    case "behind":
    case "blocked":
      return signals.problems;
    case "ready":
      return signals.ready;
    default:
      return false;
  }
}

export function askId(key: PullRequestKey, askKey: string): string {
  return `${key.account_id}:${key.id}:${askKey}`;
}

export function makeAccount(id: number, login: string, label: string): Account {
  const who = person(login);
  return {
    id,
    login,
    label,
    avatar_url: who.avatar_url,
    scopes: ["repo", "read:org"],
  };
}

function repositories(): Repository[] {
  const tracked: Repository[] = [
    { owner: "acme", name: "web", is_private: false, is_tracked: true },
    { owner: "acme", name: "api", is_private: true, is_tracked: true },
    { owner: "vuejs", name: "core", is_private: false, is_tracked: true },
  ];
  const named: Repository[] = [
    { owner: "acme", name: "dashboard", is_private: true, is_tracked: false },
    { owner: "acme", name: "billing", is_private: true, is_tracked: false },
    { owner: "acme", name: "design-tokens", is_private: true, is_tracked: false },
    { owner: "acme", name: "docs", is_private: false, is_tracked: false },
    { owner: "acme", name: "importer", is_private: true, is_tracked: false },
    { owner: "acme", name: "infra", is_private: true, is_tracked: false },
    { owner: "ada", name: "dotfiles", is_private: false, is_tracked: false },
    { owner: "ada", name: "mini-parser", is_private: false, is_tracked: false },
  ];
  const owners = ["acme", "ada", "vuejs", "prism-labs", "open-tools"];
  const others = [...named];
  let index = 1;
  while (others.length < 124) {
    const owner = owners[index % owners.length] ?? "acme";
    others.push({
      owner,
      name: `project-${String(index).padStart(3, "0")}`,
      is_private: index % 3 === 0,
      is_tracked: false,
    });
    index += 1;
  }
  return [...tracked, ...others];
}

function status(accountId: number, now: number, extra: Partial<SyncStatus> = {}): SyncStatus {
  return {
    account_id: accountId,
    phase: "waiting",
    last_synced_at: now - 20,
    next_sync_at: now + 40,
    progress: null,
    problem: null,
    unreadable: [],
    budget: { limit: 5000, remaining: 4200, resets_at: now + 3600 },
    ...extra,
  };
}

export function waitingStatus(accountId: number, now: number): SyncStatus {
  return status(accountId, now);
}

function problemStatus(
  accountId: number,
  now: number,
  problem: SyncProblem,
  extra: Partial<SyncStatus> = {},
): SyncStatus {
  return status(accountId, now, {
    last_synced_at: now - 15 * 60,
    problem,
    ...extra,
  });
}

const LONG_AUTHOR = "a-really-long-github-username-that-keeps-going-and-going";
const LONG_REPO = "a-repository-name-that-is-exactly-sixty-characters-long-0001";

function manyRow(now: number, accountId: number, index: number): Row {
  const base = plainRowBase(now, accountId, index);
  const yours = base.author?.login === "you";
  const seed: RowSeed = {
    ...base,
    title:
      index % 37 === 0
        ? `A deliberately long title for pull request ${index + 1} so the list and pane have to truncate it cleanly without overflowing anything`
        : base.title,
    author: index % 41 === 0 ? person(LONG_AUTHOR) : base.author,
    repo: index % 43 === 0 ? LONG_REPO : base.repo,
    isYours: index % 41 === 0 ? true : yours,
    lists: {
      authored: index % 41 === 0 ? true : yours,
      review_requested: base.section === "needs_review" || base.section === "team_review",
      involved: true,
      tracked: index % 5 === 0,
    },
  };
  attachManyAsks(seed, now, index);
  return makeRow(seed);
}

function manyAsk(now: number, index: number, kind: AskKind, extra: Partial<AskSeed> = {}): AskSeed {
  return {
    kind,
    at: now - (index % 30 + 1) * HOUR,
    isNew: index % 7 === 0,
    person: PEOPLE.ben,
    ...extra,
  };
}

function attachManyAsks(seed: RowSeed, now: number, index: number): void {
  const section: Section | null = seed.section;
  if (section === "needs_reply") {
    seed.asks = [
      manyAsk(now, index, "reply", {
        path: `src/worker-${index}.rs`,
        line: (index % 200) + 1,
        thread: `thread-${index}`,
        excerpt: "Could you keep this in the batch instead of passing it around?",
      }),
    ];
  } else if (section === "needs_review") {
    seed.asks = [
      manyAsk(now, index, "review_requested", {
        person: index % 2 === 0 ? PEOPLE.emeka : PEOPLE.dana,
      }),
    ];
  } else if (section === "needs_action") {
    seed.asks =
      index % 2 === 0
        ? [manyAsk(now, index, "checks_failed", { person: null, count: 2, names: ["lint", "test"] })]
        : [
            manyAsk(now, index, "changes_requested", {
              person: PEOPLE.farah,
              count: 2,
              excerpt: "Please split this into smaller commits.",
            }),
          ];
  } else if (section === "ready_to_merge") {
    seed.asks = [
      manyAsk(now, index, "ready", {
        person: PEOPLE.ada,
        names: ["ada", "ben-okafor"],
        excerpt: "Looks good to me.",
      }),
    ];
  } else if (section === "team_review") {
    seed.asks = [
      manyAsk(now, index, "team_review", {
        person: PEOPLE.dana,
        names: ["acme/platform"],
      }),
    ];
  } else if (section === "merging") {
    seed.waiting = [{ kind: "queue", since: now - 20 * 60, reviewers: [], done: 2, total: 0 }];
    seed.queue = { position: 2, entered_at: now - 20 * 60, estimated_seconds: 600 };
  } else if (section === "waiting") {
    seed.waiting =
      index % 3 === 0
        ? [{ kind: "review", since: now - 2 * DAY, reviewers: [reviewerOf("emeka"), TEAM_ACME], done: 0, total: 0 }]
        : index % 3 === 1
          ? [{ kind: "checks", since: null, reviewers: [], done: 8, total: 12 }]
          : [{ kind: "nobody_asked", since: null, reviewers: [], done: 0, total: 0 }];
  }
}

function manyRows(now: number, accountId: number): Row[] {
  const rows: Row[] = [];
  for (let index = 0; index < 500; index += 1) {
    rows.push(manyRow(now, accountId, index));
  }
  return rows;
}

function account1(): Account[] {
  return [makeAccount(1, "ada", "Personal")];
}

function baseRows(now: number): Row[] {
  return defaultRows(now, 1);
}

function quietRows(now: number): Row[] {
  return baseRows(now).filter((row) => row.section === "waiting");
}

function twoAccountRows(now: number): Row[] {
  const rows = baseRows(now);
  const shared = rows.find((row) => row.number === 482);
  if (shared === undefined) return rows;
  const copySeed: RowSeed = {
    id: "PR_kwDO_mock_482_work",
    accountId: 2,
    owner: shared.owner,
    repo: shared.repo,
    number: shared.number,
    title: shared.title,
    author: shared.author,
    isYours: false,
    section: "needs_reply",
    state: shared.state,
    status: shared.status,
    statusSince: shared.status_since,
    updatedAt: shared.updated_at,
    openedAt: shared.opened_at,
    additions: shared.additions,
    deletions: shared.deletions,
    changedFiles: shared.changed_files,
    threads: shared.threads,
    reviewers: shared.reviewers,
    checks: shared.checks,
    labels: shared.labels,
    baseBranch: shared.base_branch,
    headBranch: shared.head_branch,
    lists: { involved: true },
    isDuplicate: true,
    asks: [
      {
        kind: "reply",
        person: PEOPLE.ben,
        at: shared.updated_at,
        isNew: true,
        thread: "thread-worker",
        comment: "comment-retry",
        path: "src-tauri/src/sync/worker.rs",
        line: 142,
        excerpt:
          "That works for the first page, but what happens to the cursor when the batch is retried after a 502?",
      },
    ],
  };
  const copy = makeRow(copySeed);
  const workRow = makeRow(
    {
      id: "PR_kwDO_mock_1206",
      accountId: 2,
      owner: "acme",
      repo: "api",
      number: 1206,
      title: "Add audit logging to the sync worker",
      author: PEOPLE.emeka,
      section: "needs_review",
      status: "in_review",
      statusSince: now - 3 * HOUR,
      updatedAt: now - 3 * HOUR,
      openedAt: now - 3 * HOUR,
      additions: 180,
      deletions: 20,
      changedFiles: 4,
      reviewers: [reviewerState(reviewerOf("ada"), "pending", now - 3 * HOUR)],
      checks: { state: "passed", total: 8, passed: 8 },
      asks: [
        {
          kind: "review_requested",
          person: PEOPLE.emeka,
          at: now - 3 * HOUR,
          isNew: true,
        },
      ],
      lists: { review_requested: true },
    },
  );
  return [...rows, copy, workRow];
}

function buildState(scenario: ScenarioName, now: number): DemoState {
  let accounts: Account[] = account1();
  let rows: Row[] = baseRows(now);
  let archived: Row[] = defaultArchiveRows(now, 1);
  let statuses: SyncStatus[] = [status(1, now)];
  let repos = repositories();

  switch (scenario) {
    case "empty":
      rows = [];
      archived = [];
      break;
    case "quiet":
      rows = quietRows(now);
      break;
    case "new":
      accounts = [];
      rows = [];
      archived = [];
      statuses = [];
      repos = [];
      break;
    case "first-sync":
      rows = [];
      archived = [];
      statuses = [
        status(1, now, {
          phase: "syncing",
          last_synced_at: null,
          next_sync_at: null,
          progress: { done: 12, total: 30 },
        }),
      ];
      break;
    case "offline":
      statuses = [problemStatus(1, now, "offline", { last_synced_at: now - 15 * 60 })];
      break;
    case "signed-out":
      statuses = [
        problemStatus(1, now, "signed_out", { last_synced_at: now - 2 * HOUR }),
      ];
      break;
    case "limited":
      statuses = [
        problemStatus(1, now, "rate_limited", {
          last_synced_at: now - 30 * 60,
          budget: { limit: 5000, remaining: 140, resets_at: now + 10 * 60 },
        }),
      ];
      break;
    case "outage":
      statuses = [problemStatus(1, now, "outage")];
      break;
    case "keychain":
      statuses = [problemStatus(1, now, "keychain")];
      break;
    case "unexpected":
      statuses = [problemStatus(1, now, "unexpected")];
      break;
    case "unreadable":
      statuses = [
        status(1, now, {
          unreadable: ["acme/web#12", "acme/private#7"],
        }),
      ];
      break;
    case "two-accounts":
      accounts = [makeAccount(1, "ada", "Personal"), makeAccount(2, "ben-okafor", "Work")];
      rows = twoAccountRows(now);
      archived = defaultArchiveRows(now, 1);
      statuses = [status(1, now), status(2, now, { last_synced_at: now - 90 })];
      break;
    case "many":
      rows = manyRows(now, 1);
      archived = [];
      break;
    case "default":
    default:
      break;
  }

  const state: DemoState = {
    scenario,
    now,
    revision: 1,
    accounts,
    repositories: repos,
    rows,
    archived,
    settings: defaultSettings(),
    atLogin: "off",
    statuses,
    unseen: new Set(),
    seen: new Set(),
    nextAccountId: Math.max(1, ...accounts.map((account) => account.id)) + 1,
    pendingOpen: null,
  };
  for (const row of [...rows, ...state.archived]) {
    for (const ask of row.asks) {
      if (ask.is_new) state.unseen.add(askId(row.key, ask.key));
    }
  }
  return state;
}

export function createDemoState(scenario: ScenarioName, now: number): DemoState {
  return buildState(scenario, now);
}
