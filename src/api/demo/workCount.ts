import type {
  Person,
  ReviewState,
  State,
  WorkItem,
  WorkNumbers,
  WorkPart,
  WorkPerson,
  WorkRepository,
  WorkSpan,
  WorkStats,
} from "../types";

export interface DemoDraftChange {
  readonly at: number;
  readonly is_draft: boolean;
}

export interface DemoPastReview {
  readonly author: Person | null;
  readonly state: ReviewState;
  readonly at: number;
  readonly comments: number;
}

export interface DemoPastPullRequest {
  readonly id: string;
  readonly owner: string;
  readonly repo: string;
  readonly number: number;
  readonly url: string;
  readonly title: string;
  readonly author: Person | null;
  readonly is_yours: boolean;
  readonly state: State;
  readonly is_draft: boolean;
  readonly opened_at: number;
  readonly updated_at: number;
  readonly closed_at: number | null;
  readonly additions: number;
  readonly deletions: number;
  readonly draft_changes: readonly DemoDraftChange[];
  readonly asked_at: readonly number[];
  readonly reviews: readonly DemoPastReview[];
}

export function emptyWorkNumbers(): WorkNumbers {
  return {
    opened: 0,
    merged: 0,
    closed: 0,
    additions: 0,
    deletions: 0,
    merged_after_review: 0,
    merged_first_try: 0,
    merge_seconds: null,
    first_review_seconds: null,
    reviewed: 0,
    approved: 0,
    changes_requested: 0,
    commented: 0,
    code_comments: 0,
    answer_seconds: null,
  };
}

function address(pr: Pick<DemoPastPullRequest, "owner" | "repo" | "number">): string {
  return `${pr.owner}/${pr.repo}#${pr.number}`.toLowerCase();
}

function sameLogin(a: string, b: string): boolean {
  return a.toLowerCase() === b.toLowerCase();
}

function byTime<T extends { readonly at: number }>(a: T, b: T): number {
  return a.at - b.at;
}

function inRange(at: number | null | undefined, from: number, to: number): boolean {
  return typeof at === "number" && at >= from && at < to;
}

function median(samples: readonly number[]): number | null {
  if (samples.length === 0) return null;
  const sorted = samples.slice().sort((a, b) => a - b);
  return sorted[Math.floor((sorted.length - 1) / 2)] ?? null;
}

function uniqueRole(
  entries: readonly DemoPastPullRequest[],
  yours: boolean,
): DemoPastPullRequest[] {
  const seen = new Set<string>();
  const kept: DemoPastPullRequest[] = [];
  for (const pr of entries) {
    if (pr.is_yours !== yours) continue;
    const key = address(pr);
    if (seen.has(key)) continue;
    seen.add(key);
    kept.push(pr);
  }
  return kept;
}

function sortedReviews(pr: DemoPastPullRequest): DemoPastReview[] {
  return pr.reviews.slice().sort(byTime);
}

function reviewsIn(
  pr: DemoPastPullRequest,
  from: number,
  to: number,
): DemoPastReview[] {
  return sortedReviews(pr).filter((review) => inRange(review.at, from, to));
}

function isOtherPerson(review: DemoPastReview, pr: DemoPastPullRequest): boolean {
  const author = review.author;
  if (author === null || author.is_bot) return false;
  if (pr.author !== null && sameLogin(author.login, pr.author.login)) return false;
  return true;
}

function otherReviews(pr: DemoPastPullRequest): DemoPastReview[] {
  return sortedReviews(pr).filter((review) => isOtherPerson(review, pr));
}

/** The last draft change to ready at or before `at`, or else when it opened. */
function readyAt(pr: DemoPastPullRequest, at: number): number {
  let latest: number | null = null;
  for (const change of pr.draft_changes) {
    if (change.is_draft || change.at > at) continue;
    if (latest === null || change.at > latest) latest = change.at;
  }
  return latest ?? pr.opened_at;
}

function wasDraftAt(pr: DemoPastPullRequest, at: number): boolean {
  const changes = pr.draft_changes.slice().sort(byTime);
  let before: DemoDraftChange | null = null;
  let after: DemoDraftChange | null = null;
  for (const change of changes) {
    if (change.at <= at) before = change;
    else if (after === null) after = change;
  }
  if (before !== null) return before.is_draft;
  if (after !== null) return !after.is_draft;
  return pr.is_draft;
}

function becameReadyBetween(pr: DemoPastPullRequest, from: number, to: number): number | null {
  let ready: number | null = null;
  for (const change of pr.draft_changes) {
    if (change.is_draft || change.at < from || change.at > to) continue;
    if (ready === null || change.at > ready) ready = change.at;
  }
  return ready;
}

interface AnswerSample {
  readonly at: number;
  readonly seconds: number;
}

function answerSamplesFor(pr: DemoPastPullRequest): AnswerSample[] {
  const asks = pr.asked_at.slice().sort((a, b) => a - b);
  const samples: AnswerSample[] = [];
  let nextAsk = 0;
  for (const review of sortedReviews(pr)) {
    const ask = asks[nextAsk];
    if (ask === undefined || ask > review.at) continue;
    let start = ask;
    if (wasDraftAt(pr, ask)) {
      const ready = becameReadyBetween(pr, ask, review.at);
      if (ready !== null) start = ready;
    }
    samples.push({ at: review.at, seconds: Math.max(0, review.at - start) });
    while (nextAsk < asks.length && (asks[nextAsk] ?? Number.POSITIVE_INFINITY) <= review.at) {
      nextAsk += 1;
    }
  }
  return samples;
}

function verdictFrom(reviews: readonly DemoPastReview[]): ReviewState {
  const ordered = reviews.slice().sort(byTime);
  for (let index = ordered.length - 1; index >= 0; index -= 1) {
    const state = ordered[index]?.state;
    if (state === "approved" || state === "changes_requested") return state;
  }
  return "commented";
}

interface MergedFact {
  readonly pr: DemoPastPullRequest;
  readonly at: number;
  readonly seconds: number;
  readonly humanReviews: readonly DemoPastReview[];
  readonly verdict: ReviewState | null;
  readonly firstTry: boolean;
}

function mergedFact(pr: DemoPastPullRequest): MergedFact | null {
  if (pr.state !== "merged") return null;
  const at = pr.closed_at;
  if (at === null) return null;
  const seconds = Math.max(0, at - readyAt(pr, at));
  const humanReviews = otherReviews(pr).filter((review) => review.at <= at);
  const changesRequested = humanReviews.some((review) => review.state === "changes_requested");
  return {
    pr,
    at,
    seconds,
    humanReviews,
    verdict:
      humanReviews.length === 0 ? null : changesRequested ? "changes_requested" : "approved",
    firstTry: humanReviews.length > 0 && !changesRequested,
  };
}

function collectMerged(
  own: readonly DemoPastPullRequest[],
  from: number,
  to: number,
): MergedFact[] {
  const facts: MergedFact[] = [];
  for (const pr of own) {
    const fact = mergedFact(pr);
    if (fact !== null && inRange(fact.at, from, to)) facts.push(fact);
  }
  return facts;
}

interface ReviewedFact {
  readonly pr: DemoPastPullRequest;
  readonly firstAt: number;
  readonly lastAt: number;
  readonly verdict: ReviewState;
  readonly lastSample: number | null;
}

function reviewedFacts(
  reviewed: readonly DemoPastPullRequest[],
  from: number,
  to: number,
): ReviewedFact[] {
  const facts: ReviewedFact[] = [];
  for (const pr of reviewed) {
    const inTime = reviewsIn(pr, from, to);
    const first = inTime[0];
    const last = inTime[inTime.length - 1];
    if (first === undefined || last === undefined) continue;
    const samples = answerSamplesFor(pr).filter((sample) => inRange(sample.at, from, to));
    const lastSample = samples[samples.length - 1]?.seconds ?? null;
    facts.push({
      pr,
      firstAt: first.at,
      lastAt: last.at,
      verdict: verdictFrom(inTime),
      lastSample,
    });
  }
  return facts;
}

function countNumbers(
  own: readonly DemoPastPullRequest[],
  reviewed: readonly DemoPastPullRequest[],
  from: number,
  to: number,
): WorkNumbers {
  const numbers = emptyWorkNumbers();
  const mergeSamples: number[] = [];
  const firstReviewSamples: number[] = [];
  for (const pr of own) {
    if (inRange(pr.opened_at, from, to)) numbers.opened += 1;
    const fact = mergedFact(pr);
    if (fact !== null && inRange(fact.at, from, to)) {
      numbers.merged += 1;
      numbers.additions += pr.additions;
      numbers.deletions += pr.deletions;
      mergeSamples.push(fact.seconds);
      if (fact.humanReviews.length > 0) {
        numbers.merged_after_review += 1;
        if (fact.firstTry) numbers.merged_first_try += 1;
      }
    }
    if (pr.state === "closed" && inRange(pr.closed_at, from, to)) numbers.closed += 1;
    const firstOther = otherReviews(pr)[0];
    if (firstOther !== undefined && inRange(firstOther.at, from, to)) {
      firstReviewSamples.push(Math.max(0, firstOther.at - readyAt(pr, firstOther.at)));
    }
  }
  numbers.merge_seconds = median(mergeSamples);
  numbers.first_review_seconds = median(firstReviewSamples);

  const reviewedNow = reviewedFacts(reviewed, from, to);
  numbers.reviewed = reviewedNow.length;
  for (const fact of reviewedNow) {
    if (fact.verdict === "approved") numbers.approved += 1;
    else if (fact.verdict === "changes_requested") numbers.changes_requested += 1;
    else numbers.commented += 1;
  }
  for (const pr of reviewed) {
    for (const review of reviewsIn(pr, from, to)) numbers.code_comments += review.comments;
  }
  const answerSamples: number[] = [];
  for (const pr of reviewed) {
    for (const sample of answerSamplesFor(pr)) {
      if (inRange(sample.at, from, to)) answerSamples.push(sample.seconds);
    }
  }
  numbers.answer_seconds = median(answerSamples);
  return numbers;
}

function findPart(edges: readonly number[], at: number): number {
  for (let index = 0; index < edges.length - 1; index += 1) {
    const start = edges[index];
    const end = edges[index + 1];
    if (start === undefined || end === undefined) continue;
    if (at >= start && at < end) return index;
  }
  return -1;
}

function buildParts(
  span: WorkSpan,
  merged: readonly MergedFact[],
  reviewed: readonly ReviewedFact[],
): WorkPart[] {
  const parts: WorkPart[] = [];
  for (let index = 0; index < span.edges.length - 1; index += 1) {
    const from = span.edges[index];
    if (from !== undefined) parts.push({ from, merged: 0, reviewed: 0 });
  }
  for (const fact of merged) {
    const part = parts[findPart(span.edges, fact.at)];
    if (part !== undefined) part.merged += 1;
  }
  for (const fact of reviewed) {
    const part = parts[findPart(span.edges, fact.firstAt)];
    if (part !== undefined) part.reviewed += 1;
  }
  return parts;
}

interface RepoAccumulator {
  readonly owner: string;
  readonly name: string;
  merged: number;
  reviewed: number;
  readonly samples: number[];
}

function repoFor(
  map: Map<string, RepoAccumulator>,
  pr: DemoPastPullRequest,
): RepoAccumulator {
  const key = `${pr.owner}/${pr.repo}`.toLowerCase();
  const existing = map.get(key);
  if (existing !== undefined) return existing;
  const made: RepoAccumulator = {
    owner: pr.owner,
    name: pr.repo,
    merged: 0,
    reviewed: 0,
    samples: [],
  };
  map.set(key, made);
  return made;
}

function buildRepositories(
  merged: readonly MergedFact[],
  reviewed: readonly ReviewedFact[],
): WorkRepository[] {
  const map = new Map<string, RepoAccumulator>();
  for (const fact of merged) {
    const accumulator = repoFor(map, fact.pr);
    accumulator.merged += 1;
    accumulator.samples.push(fact.seconds);
  }
  for (const fact of reviewed) {
    repoFor(map, fact.pr).reviewed += 1;
  }
  const list: WorkRepository[] = [];
  for (const entry of map.values()) {
    list.push({
      owner: entry.owner,
      name: entry.name,
      merged: entry.merged,
      reviewed: entry.reviewed,
      merge_seconds: median(entry.samples),
    });
  }
  return list.sort(
    (a, b) =>
      b.merged + b.reviewed - (a.merged + a.reviewed) ||
      `${a.owner}/${a.name}`.localeCompare(`${b.owner}/${b.name}`),
  );
}

interface PersonAccumulator {
  person: Person;
  readonly yours: Set<string>;
  readonly theirs: Set<string>;
}

function countablePerson(person: Person | null): person is Person {
  if (person === null || person.is_bot) return false;
  return person.login.toLowerCase() !== "you";
}

function personFor(map: Map<string, PersonAccumulator>, person: Person): PersonAccumulator {
  const key = person.login.toLowerCase();
  const existing = map.get(key);
  if (existing !== undefined) {
    if (existing.person.avatar_url === null && person.avatar_url !== null) {
      existing.person = { ...existing.person, avatar_url: person.avatar_url };
    }
    return existing;
  }
  const made: PersonAccumulator = {
    person,
    yours: new Set<string>(),
    theirs: new Set<string>(),
  };
  map.set(key, made);
  return made;
}

function buildPeople(
  own: readonly DemoPastPullRequest[],
  reviewed: readonly ReviewedFact[],
  from: number,
  to: number,
): WorkPerson[] {
  const map = new Map<string, PersonAccumulator>();
  for (const pr of own) {
    const key = address(pr);
    for (const review of otherReviews(pr)) {
      if (!inRange(review.at, from, to) || !countablePerson(review.author)) continue;
      personFor(map, review.author).yours.add(key);
    }
  }
  for (const fact of reviewed) {
    const author = fact.pr.author;
    if (!countablePerson(author)) continue;
    personFor(map, author).theirs.add(address(fact.pr));
  }
  const people: WorkPerson[] = [];
  for (const entry of map.values()) {
    const reviewed_yours = entry.yours.size;
    const you_reviewed = entry.theirs.size;
    if (reviewed_yours === 0 && you_reviewed === 0) continue;
    people.push({ person: entry.person, reviewed_yours, you_reviewed });
  }
  return people.sort(
    (a, b) =>
      b.reviewed_yours + b.you_reviewed - (a.reviewed_yours + a.you_reviewed) ||
      a.person.login.toLowerCase().localeCompare(b.person.login.toLowerCase()),
  );
}

function workItem(
  pr: DemoPastPullRequest,
  at: number,
  seconds: number | null,
  verdict: ReviewState | null,
): WorkItem {
  return {
    owner: pr.owner,
    repo: pr.repo,
    number: pr.number,
    url: pr.url,
    title: pr.title,
    author: pr.author,
    state: pr.state,
    is_draft: pr.is_draft,
    additions: pr.additions,
    deletions: pr.deletions,
    at,
    seconds,
    verdict,
  };
}

function byNewest(a: WorkItem, b: WorkItem): number {
  if (b.at !== a.at) return b.at - a.at;
  if (a.url < b.url) return -1;
  if (a.url > b.url) return 1;
  return 0;
}

export function countWork(
  entries: readonly DemoPastPullRequest[],
  span: WorkSpan,
): WorkStats {
  const own = uniqueRole(entries, true);
  const reviewed = uniqueRole(entries, false);
  const start = span.edges[0] ?? 0;
  const end = span.edges[span.edges.length - 1] ?? start;
  const now = countNumbers(own, reviewed, start, end);
  const before = countNumbers(own, reviewed, span.previous_from, start);
  const mergedNow = collectMerged(own, start, end);
  const reviewedNow = reviewedFacts(reviewed, start, end);
  const mergedItems = mergedNow
    .map((fact) => workItem(fact.pr, fact.at, fact.seconds, fact.verdict))
    .sort(byNewest);
  const reviewedItems = reviewedNow
    .map((fact) => workItem(fact.pr, fact.lastAt, fact.lastSample, fact.verdict))
    .sort(byNewest);
  return {
    now,
    before,
    parts: buildParts(span, mergedNow, reviewedNow),
    repositories: buildRepositories(mergedNow, reviewedNow),
    people: buildPeople(own, reviewedNow, start, end),
    merged: mergedItems,
    reviewed: reviewedItems,
  };
}
