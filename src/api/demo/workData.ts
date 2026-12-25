import type { Person, Row, State } from "../types";
import type { DemoState } from "./scenarios";
import { PEOPLE, person } from "./people";
import type { Look, PastOwn, PastReview } from "./workCount";

const SELF = PEOPLE.you;
const OTHERS = [PEOPLE.ada, PEOPLE.ben, PEOPLE.chi, PEOPLE.dana, PEOPLE.emeka, PEOPLE.farah];
const REPOS = ["web", "web", "web", "api", "api", "dashboard", "dashboard", "docs"];
const TITLES = [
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

function daySeed(accountId: number, year: number, month: number, day: number): number {
  const dayNumber = Math.floor(Date.UTC(year, month, day) / 86_400_000);
  return (Math.imul(accountId, 0x9e3779b1) ^ Math.imul(dayNumber, 0x85ebca6b)) >>> 0;
}

function pick<T>(rng: () => number, items: readonly T[]): T {
  const value = items[Math.min(items.length - 1, Math.floor(rng() * items.length))];
  if (value === undefined) throw new Error("empty pick list");
  return value;
}

const atLocal = (year: number, month: number, day: number, hour: number, minute = 0): number =>
  Math.floor(new Date(year, month, day, hour, minute).getTime() / 1000);

function countFor(mean: number, rng: () => number): number {
  if (mean <= 0) return 0;
  const spread = mean * (0.65 + 0.7 * rng());
  const base = Math.floor(spread);
  return base + (rng() < spread - base ? 1 : 0);
}

const monthWave = (year: number, month: number, salt: number): number =>
  1 + 0.24 * Math.sin((year * 12 + month) * 1.37 + salt) + 0.11 * Math.sin((year * 12 + month) * 0.53 + salt * 1.7);

function nextLook(rng: () => number, number: number, state: State, author: Person, isDraft = false): Look {
  const repo = pick(rng, REPOS);
  return {
    id: `PR_past_${number}`, owner: "acme", repo, number, url: `https://github.com/acme/${repo}/pull/${number}`,
    title: pick(rng, TITLES), author, state, is_draft: isDraft,
    additions: 4 + Math.floor(rng() * 360), deletions: Math.floor(rng() * 180),
  };
}

function makeOwn(rng: () => number, number: number, year: number, month: number, day: number, merged: boolean): PastOwn {
  const closedAt = atLocal(year, month, day, 10 + Math.floor(rng() * 7), Math.floor(rng() * 60));
  const openedAt = atLocal(year, month, day - (1 + Math.floor(rng() * 9)), 8 + Math.floor(rng() * 9), Math.floor(rng() * 60));
  const look = nextLook(rng, number, merged ? "merged" : "closed", SELF);
  if (!merged) {
    return { look, opened_at: openedAt, closed_at: closedAt, seconds: null, reviewers: [], first_review: null, verdict: null };
  }
  const reviewers: Person[] = [];
  let firstReview: PastOwn["first_review"] = null;
  let verdict: PastOwn["verdict"] = null;
  if (rng() < 0.75) {
    const first = pick(rng, OTHERS);
    const second = pick(rng, OTHERS);
    reviewers.push(first);
    if (second.login !== first.login && rng() < 0.35) reviewers.push(second);
    verdict = rng() < 0.3 ? "changes_requested" : "approved";
    const span = closedAt - openedAt;
    const at = Math.min(closedAt - 60, openedAt + Math.max(60, Math.floor(span * (0.15 + rng() * 0.35))));
    firstReview = { at, seconds: at - openedAt };
  }
  return { look, opened_at: openedAt, closed_at: closedAt, seconds: closedAt - openedAt, reviewers, first_review: firstReview, verdict };
}

function makeReview(rng: () => number, number: number, year: number, month: number, day: number): PastReview {
  const at = atLocal(year, month, day, 11 + Math.floor(rng() * 6), Math.floor(rng() * 60));
  const stateRoll = rng();
  const state: State = stateRoll < 0.55 ? "merged" : stateRoll < 0.85 ? "open" : "closed";
  const look = nextLook(rng, number, state, pick(rng, OTHERS));
  const verdictRoll = rng();
  const verdict = verdictRoll < 0.55 ? "approved" : verdictRoll < 0.8 ? "commented" : "changes_requested";
  return { look, at, seconds: rng() < 0.7 ? 60 + Math.floor(rng() * 65_000) : null, verdict, comments: Math.floor(rng() * 7) };
}

interface Generated { readonly own: readonly PastOwn[]; readonly reviewed: readonly PastReview[]; }

const cache = new Map<string, Generated>();

function generate(accountId: number, today: Date): Generated {
  const own: PastOwn[] = [];
  const reviewed: PastReview[] = [];
  let number = 2000 + (accountId - 1) * 3000;
  const end = new Date(today.getFullYear(), today.getMonth(), today.getDate());
  const start = new Date(today.getFullYear(), today.getMonth() - 24, today.getDate());
  for (let cursor = start; cursor.getTime() <= end.getTime(); cursor = new Date(cursor.getFullYear(), cursor.getMonth(), cursor.getDate() + 1)) {
    const year = cursor.getFullYear(), month = cursor.getMonth(), day = cursor.getDate();
    const rng = mulberry32(daySeed(accountId, year, month, day));
    const weekday = cursor.getDay() === 0 || cursor.getDay() === 6 ? 0.08 : 1;
    const scale = accountId === 1 ? 1 : accountId === 2 ? 1 / 3 : 0.5;
    const merged = countFor(0.9 * scale * monthWave(year, month, accountId) * weekday, rng);
    const closed = countFor(0.1 * scale * monthWave(year, month, accountId) * weekday, rng);
    const reviews = countFor(1.6 * scale * monthWave(year, month, accountId + 11) * weekday, rng);
    for (let index = 0; index < merged; index += 1) own.push(makeOwn(rng, ++number, year, month, day, true));
    for (let index = 0; index < closed; index += 1) own.push(makeOwn(rng, ++number, year, month, day, false));
    for (let index = 0; index < reviews; index += 1) reviewed.push(makeReview(rng, ++number, year, month, day));
  }
  return { own, reviewed };
}

/** The made-up work, leaving out anything that comes after `nowSeconds`. */
export function generatedWork(accountId: number, nowSeconds: number): Generated {
  const today = new Date(nowSeconds * 1000);
  const key = `${accountId}:${today.getFullYear()}-${today.getMonth()}-${today.getDate()}`;
  let full = cache.get(key);
  if (full === undefined) {
    full = generate(accountId, today);
    cache.set(key, full);
  }
  return {
    own: full.own.filter((entry) => entry.closed_at !== null && entry.closed_at <= nowSeconds),
    reviewed: full.reviewed.filter((entry) => entry.at <= nowSeconds),
  };
}

function pastOwnFromRow(row: Row): PastOwn {
  const completed = row.reviewers.filter((reviewer) => reviewer.progress !== "pending" && reviewer.reviewer.kind === "person");
  const reviewers = completed.map((reviewer) => person(reviewer.reviewer.name));
  const times = completed.flatMap((reviewer) => (reviewer.at === null ? [] : [reviewer.at]));
  const at = times.length > 0 ? Math.min(...times) : (row.closed_at ?? row.updated_at);
  const first_review = completed.length > 0 ? { at, seconds: Math.max(0, at - row.opened_at) } : null;
  const verdict = row.state === "merged" && completed.length > 0 ? (completed.some((reviewer) => reviewer.progress === "changes_requested") ? "changes_requested" : "approved") : null;
  const closed_at = row.closed_at;
  return {
    look: { id: row.key.id, owner: row.owner, repo: row.repo, number: row.number, url: row.url, title: row.title, author: row.author, state: row.state, is_draft: row.status === "draft", additions: row.additions, deletions: row.deletions },
    opened_at: row.opened_at, closed_at,
    seconds: row.state === "merged" && closed_at !== null ? Math.max(0, closed_at - row.opened_at) : null,
    reviewers, first_review, verdict,
  };
}

/** The demo's own pull requests in every state, so an open one counts as opened. */
export function demoRowEntries(state: DemoState, accountId: number): PastOwn[] {
  const kept: PastOwn[] = [];
  for (const row of [...state.rows, ...state.archived]) {
    if (row.key.account_id !== accountId || !row.is_yours) continue;
    if (row.opened_at > state.now || (row.closed_at !== null && row.closed_at > state.now)) continue;
    kept.push(pastOwnFromRow(row));
  }
  return kept;
}
