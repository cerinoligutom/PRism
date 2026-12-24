import type { Person, ReviewerState, Row, State } from "../types";
import type { DemoState } from "./scenarios";
import { PEOPLE, person } from "./people";
import type {
  DemoDraftChange,
  DemoPastPullRequest,
  DemoPastReview,
} from "./workCount";

const SELF = PEOPLE.you;
const OTHER_PEOPLE: readonly Person[] = [
  PEOPLE.ada,
  PEOPLE.ben,
  PEOPLE.chi,
  PEOPLE.dana,
  PEOPLE.emeka,
  PEOPLE.farah,
];
const REVIEWER_BOTS: readonly Person[] = [PEOPLE.renovate, PEOPLE.coderabbit];

const REPOSITORIES: readonly { readonly owner: string; readonly repo: string }[] = [
  { owner: "acme", repo: "web" },
  { owner: "acme", repo: "web" },
  { owner: "acme", repo: "web" },
  { owner: "acme", repo: "api" },
  { owner: "acme", repo: "api" },
  { owner: "acme", repo: "dashboard" },
  { owner: "acme", repo: "dashboard" },
  { owner: "acme", repo: "docs" },
];

const TITLES: readonly string[] = [
  "Pin the base image of the workers",
  "Drop the legacy timeline fallback",
  "Add the retry budget to the sync report",
  "Show how long a check has been running",
  "Read the time zone from the account",
  "Forward keyboard focus to the opened pane",
  "Handle a deleted reviewer in the thread bar",
  "Keep the scroll position after a refresh",
  "Add a test for the midnight edges",
  "Replace the clock icon with a timer",
  "Fix the overflow in the settings table",
  "Cache the repository list for a minute",
  "Retry a failed search once",
  "Simplify the rule that picks the next section",
  "Move the avatar ring to the reviewer bar",
  "Tidy the spacing in the review summary",
  "Add a command to reopen the last closed tab",
  "Stop the sync when the token expires",
  "Show the oldest open thread first",
  "Use the local day for the activity group",
  "Handle an empty response from the search",
  "Avoid a refetch when nothing changed",
  "Keep the merge queue position in the row",
  "Name the repository in the work report",
  "Add the history status to the header",
  "Split the pull request list into two columns",
  "Fix the focus ring on the range buttons",
  "Read the theme from the system settings",
  "Make the progress bar accessible",
  "Drop the unused label from the view",
  "Fix a crash when the archive is empty",
  "Add a keyboard shortcut for the next page",
  "Count the review comments once",
  "Show the author on reviewed pull requests",
  "Make the empty state explain the numbers",
  "Tighten the layout at 700 pixels",
  "Handle a pull request with no reviews",
  "Round the time to merge to hours",
  "Keep the old stats until the new ones arrive",
  "Load older history when the range widens",
];

function mulberry32(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let value = state;
    value = Math.imul(value ^ (value >>> 15), value | 1);
    value ^= value + Math.imul(value ^ (value >>> 7), value | 61);
    return ((value ^ (value >>> 14)) >>> 0) / 4294967296;
  };
}

function dayNumber(year: number, month: number, day: number): number {
  return Math.floor(Date.UTC(year, month, day) / 86_400_000);
}

function daySeed(accountId: number, year: number, month: number, day: number): number {
  return (
    (Math.imul(accountId, 0x9e3779b1) ^ Math.imul(dayNumber(year, month, day), 0x85ebca6b)) >>>
    0
  );
}

function pick<T>(rng: () => number, items: readonly T[]): T {
  const index = Math.min(items.length - 1, Math.floor(rng() * items.length));
  const value = items[index];
  if (value === undefined) throw new Error("empty pick list");
  return value;
}

function atLocal(
  year: number,
  month: number,
  day: number,
  hour: number,
  minute = 0,
): number {
  return Math.floor(new Date(year, month, day, hour, minute).getTime() / 1000);
}

function countFor(mean: number, rng: () => number): number {
  if (mean <= 0) return 0;
  const spread = mean * (0.65 + 0.7 * rng());
  const base = Math.floor(spread);
  return base + (rng() < spread - base ? 1 : 0);
}

function monthWave(year: number, month: number, salt: number): number {
  const index = year * 12 + month;
  return (
    1 +
    0.24 * Math.sin(index * 1.37 + salt) +
    0.11 * Math.sin(index * 0.53 + salt * 1.7)
  );
}

function accountScale(accountId: number): number {
  if (accountId === 1) return 1;
  if (accountId === 2) return 1 / 3;
  return 0.5;
}

function prUrl(owner: string, repo: string, number: number): string {
  return `https://github.com/${owner}/${repo}/pull/${number}`;
}

interface Basics {
  readonly id: string;
  readonly owner: string;
  readonly repo: string;
  readonly number: number;
  readonly url: string;
  readonly title: string;
}

function basicsFor(
  rng: () => number,
  accountId: number,
  dayIndex: number,
  slot: number,
  number: number,
): Basics {
  const repository = pick(rng, REPOSITORIES);
  return {
    id: `PR_demo_${accountId}_${dayIndex}_${slot}`,
    owner: repository.owner,
    repo: repository.repo,
    number,
    url: prUrl(repository.owner, repository.repo, number),
    title: pick(rng, TITLES),
  };
}

function randomLines(rng: () => number): { additions: number; deletions: number } {
  return {
    additions: 4 + Math.floor(rng() * 360),
    deletions: Math.floor(rng() * 180),
  };
}

function draftPlan(
  rng: () => number,
  openedAt: number,
  closedAt: number,
): DemoDraftChange[] {
  const window = closedAt - openedAt;
  if (window < 6 * 3600 || rng() > 0.3) return [];
  const ready = openedAt + Math.floor(window * (0.12 + rng() * 0.2));
  if (ready >= closedAt - 600) return [];
  if (rng() < 0.25) {
    const draftAgain = ready + Math.max(600, Math.floor((closedAt - ready) * 0.25));
    const readyAgain = draftAgain + Math.max(600, Math.floor((closedAt - draftAgain) * 0.35));
    if (readyAgain < closedAt - 300) {
      return [
        { at: ready, is_draft: false },
        { at: draftAgain, is_draft: true },
        { at: readyAgain, is_draft: false },
      ];
    }
  }
  return [{ at: ready, is_draft: false }];
}

function readyFrom(changes: readonly DemoDraftChange[], openedAt: number): number {
  let ready = openedAt;
  for (const change of changes) {
    if (!change.is_draft && change.at >= openedAt) ready = Math.max(ready, change.at);
  }
  return ready;
}

function ownReviews(
  rng: () => number,
  readyAt: number,
  closedAt: number,
): DemoPastReview[] {
  const window = closedAt - readyAt;
  if (window <= 120) return [];
  const roll = rng();
  if (roll < 0.75) {
    const firstAt = Math.min(
      closedAt - 60,
      readyAt + Math.max(60, Math.floor(window * (0.15 + rng() * 0.35))),
    );
    const reviewer = pick(rng, OTHER_PEOPLE);
    const changes = rng() < 0.3;
    const reviews: DemoPastReview[] = [
      {
        author: reviewer,
        state: changes ? "changes_requested" : rng() < 0.8 ? "approved" : "commented",
        at: firstAt,
        comments: 0,
      },
    ];
    if (changes) {
      const approveAt = Math.min(
        closedAt - 1,
        Math.max(firstAt, firstAt + Math.floor((closedAt - firstAt) * 0.4)),
      );
      const secondReviewer = rng() < 0.5 ? pick(rng, OTHER_PEOPLE) : reviewer;
      reviews.push({ author: secondReviewer, state: "approved", at: approveAt, comments: 0 });
    } else if (rng() < 0.3) {
      const secondAt = Math.min(
        closedAt - 30,
        Math.max(firstAt, firstAt + Math.floor((closedAt - firstAt) * 0.5)),
      );
      reviews.push({
        author: pick(rng, OTHER_PEOPLE),
        state: "approved",
        at: secondAt,
        comments: 0,
      });
    }
    return reviews.sort((a, b) => a.at - b.at);
  }
  if (roll < 0.9) {
    const bot = pick(rng, REVIEWER_BOTS);
    const at = Math.min(
      closedAt - 60,
      readyAt + Math.max(60, Math.floor(window * 0.4)),
    );
    return [{ author: bot, state: "approved", at, comments: 0 }];
  }
  return [];
}

function makeOwnMerged(
  rng: () => number,
  accountId: number,
  year: number,
  month: number,
  day: number,
  dayIndex: number,
  slot: number,
  number: number,
): DemoPastPullRequest {
  const basics = basicsFor(rng, accountId, dayIndex, slot, number);
  const closedAt = atLocal(year, month, day, 10 + Math.floor(rng() * 7), Math.floor(rng() * 60));
  const lead = 1 + Math.floor(rng() * 9);
  const openedAt = atLocal(
    year,
    month,
    day - lead,
    8 + Math.floor(rng() * 9),
    Math.floor(rng() * 60),
  );
  const lines = randomLines(rng);
  const draftChanges = draftPlan(rng, openedAt, closedAt);
  const readyAt = readyFrom(draftChanges, openedAt);
  const reviews = ownReviews(rng, readyAt, closedAt);
  return {
    ...basics,
    author: SELF,
    is_yours: true,
    state: "merged",
    is_draft: false,
    opened_at: openedAt,
    updated_at: closedAt,
    closed_at: closedAt,
    additions: lines.additions,
    deletions: lines.deletions,
    draft_changes: draftChanges,
    asked_at: [],
    reviews,
  };
}

function makeOwnClosed(
  rng: () => number,
  accountId: number,
  year: number,
  month: number,
  day: number,
  dayIndex: number,
  slot: number,
  number: number,
): DemoPastPullRequest {
  const basics = basicsFor(rng, accountId, dayIndex, slot, number);
  const closedAt = atLocal(year, month, day, 10 + Math.floor(rng() * 7), Math.floor(rng() * 60));
  const openedAt = atLocal(
    year,
    month,
    day - (1 + Math.floor(rng() * 8)),
    8 + Math.floor(rng() * 9),
    Math.floor(rng() * 60),
  );
  const lines = randomLines(rng);
  return {
    ...basics,
    author: SELF,
    is_yours: true,
    state: "closed",
    is_draft: false,
    opened_at: openedAt,
    updated_at: closedAt,
    closed_at: closedAt,
    additions: lines.additions,
    deletions: lines.deletions,
    draft_changes: [],
    asked_at: [],
    reviews: [],
  };
}

function makeOwnOpen(
  rng: () => number,
  accountId: number,
  year: number,
  month: number,
  day: number,
  dayIndex: number,
  slot: number,
  number: number,
): DemoPastPullRequest {
  const basics = basicsFor(rng, accountId, dayIndex, slot, number);
  const openedAt = atLocal(year, month, day, 9 + Math.floor(rng() * 8), Math.floor(rng() * 60));
  const lines = randomLines(rng);
  const isDraft = rng() < 0.3;
  return {
    ...basics,
    author: SELF,
    is_yours: true,
    state: "open",
    is_draft: isDraft,
    opened_at: openedAt,
    updated_at: openedAt,
    closed_at: null,
    additions: lines.additions,
    deletions: lines.deletions,
    draft_changes: [],
    asked_at: [],
    reviews: [],
  };
}

function askedTimes(rng: () => number, openedAt: number, reviewAt: number): number[] {
  const asked: number[] = [];
  if (rng() < 0.7) {
    const gap = Math.max(1800, Math.floor((reviewAt - openedAt) * (0.2 + rng() * 0.45)));
    const ask = Math.min(reviewAt - 600, openedAt + gap);
    if (ask > openedAt) asked.push(ask);
    if (asked.length > 0 && rng() < 0.15) {
      const nextAsk = Math.min(reviewAt - 300, (asked[0] ?? ask) + 3600);
      const firstAsk = asked[0];
      if (firstAsk !== undefined && nextAsk > firstAsk) asked.push(nextAsk);
    }
  }
  return asked.sort((a, b) => a - b);
}

function reviewedReviews(
  rng: () => number,
  openedAt: number,
  reviewAt: number,
): DemoPastReview[] {
  const verdictRoll = rng();
  const verdict = verdictRoll < 0.55 ? "approved" : verdictRoll < 0.8 ? "commented" : "changes_requested";
  const comments = Math.floor(rng() * 7);
  const reviews: DemoPastReview[] = [];
  if (rng() < 0.15) {
    const earlyAt = Math.max(openedAt + 600, reviewAt - 3600);
    reviews.push({
      author: null,
      state: rng() < 0.5 ? "commented" : "changes_requested",
      at: earlyAt,
      comments: Math.floor(rng() * 4),
    });
  }
  reviews.push({ author: null, state: verdict, at: reviewAt, comments });
  return reviews.sort((a, b) => a.at - b.at);
}

function makeReviewed(
  rng: () => number,
  accountId: number,
  year: number,
  month: number,
  day: number,
  dayIndex: number,
  slot: number,
  number: number,
): DemoPastPullRequest {
  const basics = basicsFor(rng, accountId, dayIndex, slot, number);
  const reviewAt = atLocal(year, month, day, 11 + Math.floor(rng() * 6), Math.floor(rng() * 60));
  const openedAt = atLocal(
    year,
    month,
    day - (2 + Math.floor(rng() * 7)),
    8 + Math.floor(rng() * 9),
    Math.floor(rng() * 60),
  );
  const asked = askedTimes(rng, openedAt, reviewAt);
  const reviews = reviewedReviews(rng, openedAt, reviewAt);
  const stateRoll = rng();
  const state: State = stateRoll < 0.55 ? "merged" : stateRoll < 0.85 ? "open" : "closed";
  const closedAt =
    state === "open"
      ? null
      : reviewAt + Math.max(60, Math.floor(rng() * 4 * 3600));
  const lines = randomLines(rng);
  return {
    ...basics,
    author: pick(rng, OTHER_PEOPLE),
    is_yours: false,
    state,
    is_draft: false,
    opened_at: openedAt,
    updated_at: Math.max(reviewAt, closedAt ?? reviewAt),
    closed_at: closedAt,
    additions: lines.additions,
    deletions: lines.deletions,
    draft_changes: [],
    asked_at: asked,
    reviews,
  };
}

function generateEntries(accountId: number, today: Date): DemoPastPullRequest[] {
  const entries: DemoPastPullRequest[] = [];
  const scale = accountScale(accountId);
  const end = new Date(today.getFullYear(), today.getMonth(), today.getDate());
  const start = new Date(today.getFullYear(), today.getMonth() - 24, today.getDate());
  let nextNumber = 2000 + (accountId - 1) * 3000;
  for (
    let cursor = start;
    cursor.getTime() <= end.getTime();
    cursor = new Date(cursor.getFullYear(), cursor.getMonth(), cursor.getDate() + 1)
  ) {
    const year = cursor.getFullYear();
    const month = cursor.getMonth();
    const day = cursor.getDate();
    const dayIndex = dayNumber(year, month, day);
    const rng = mulberry32(daySeed(accountId, year, month, day));
    const weekday = cursor.getDay() === 0 || cursor.getDay() === 6 ? 0.08 : 1;
    const wave = monthWave(year, month, accountId);
    const mergedCount = countFor(0.9 * scale * wave * weekday, rng);
    const closedCount = countFor(0.1 * scale * wave * weekday, rng);
    const openCount = countFor(0.025 * scale * weekday, rng);
    const reviewedCount = countFor(
      1.85 * scale * monthWave(year, month, accountId + 11) * weekday,
      rng,
    );
    for (let index = 0; index < mergedCount && index < 8; index += 1) {
      nextNumber += 1;
      entries.push(
        makeOwnMerged(rng, accountId, year, month, day, dayIndex, 0 + index, nextNumber),
      );
    }
    for (let index = 0; index < closedCount && index < 4; index += 1) {
      nextNumber += 1;
      entries.push(
        makeOwnClosed(rng, accountId, year, month, day, dayIndex, 10 + index, nextNumber),
      );
    }
    for (let index = 0; index < openCount && index < 4; index += 1) {
      nextNumber += 1;
      entries.push(
        makeOwnOpen(rng, accountId, year, month, day, dayIndex, 20 + index, nextNumber),
      );
    }
    for (let index = 0; index < reviewedCount && index < 9; index += 1) {
      nextNumber += 1;
      entries.push(
        makeReviewed(rng, accountId, year, month, day, dayIndex, 30 + index, nextNumber),
      );
    }
  }
  return entries;
}

const generatedCache = new Map<string, readonly DemoPastPullRequest[]>();

/** Around 24 months of made-up work, the same for the same local day. */
export function generatedEntries(
  accountId: number,
  nowSeconds: number,
): readonly DemoPastPullRequest[] {
  const today = new Date(nowSeconds * 1000);
  const key = `${accountId}:${today.getFullYear()}-${today.getMonth()}-${today.getDate()}`;
  const cached = generatedCache.get(key);
  if (cached !== undefined) return cached;
  const entries = generateEntries(accountId, today);
  generatedCache.set(key, entries);
  return entries;
}

function reviewFromRow(
  reviewer: ReviewerState,
  row: Row,
): DemoPastReview | null {
  if (reviewer.progress === "pending" || reviewer.reviewer.kind === "team") return null;
  const author = person(reviewer.reviewer.name, reviewer.reviewer.kind === "bot");
  return {
    author,
    state: reviewer.progress,
    at: reviewer.at ?? row.closed_at ?? row.updated_at,
    comments: 0,
  };
}

function fromRow(row: Row): DemoPastPullRequest {
  const closedAt = row.closed_at ?? row.updated_at;
  const reviews: DemoPastReview[] = [];
  for (const reviewer of row.reviewers) {
    const review = reviewFromRow(reviewer, row);
    if (review !== null) reviews.push(review);
  }
  reviews.sort((a, b) => a.at - b.at);
  return {
    id: row.key.id,
    owner: row.owner,
    repo: row.repo,
    number: row.number,
    url: row.url,
    title: row.title,
    author: row.author,
    is_yours: true,
    state: row.state,
    is_draft: false,
    opened_at: row.opened_at,
    updated_at: row.updated_at,
    closed_at: closedAt,
    additions: row.additions,
    deletions: row.deletions,
    draft_changes: [],
    asked_at: [],
    reviews,
  };
}

/** The demo's own merged and closed pull requests, so a click can open them in PRism. */
export function demoRowEntries(
  state: DemoState,
  accountId: number,
): DemoPastPullRequest[] {
  const seen = new Set<string>();
  const entries: DemoPastPullRequest[] = [];
  for (const row of [...state.rows, ...state.archived]) {
    if (row.key.account_id !== accountId) continue;
    if (!row.is_yours) continue;
    if (row.state !== "merged" && row.state !== "closed") continue;
    if (row.closed_at === null) continue;
    if (seen.has(row.key.id)) continue;
    seen.add(row.key.id);
    entries.push(fromRow(row));
  }
  return entries;
}
