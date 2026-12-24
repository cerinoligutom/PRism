import type { Person, WorkItem, WorkNumbers, WorkPart, WorkPerson, WorkRepository, WorkSpan, WorkStats } from "../types";

export type Look = Pick<
  WorkItem,
  "owner" | "repo" | "number" | "url" | "title" | "author" | "state" | "is_draft" | "additions" | "deletions"
>;

/** One of your own. */
export interface PastOwn {
  readonly look: Look;
  readonly opened_at: number;
  readonly closed_at: number | null;
  /** From ready for review until merged. */
  readonly seconds: number | null;
  /** The people who reviewed it, all at the time of the first review. */
  readonly reviewers: readonly Person[];
  readonly first_review: { readonly at: number; readonly seconds: number } | null;
  readonly verdict: "approved" | "changes_requested" | null;
}

/** One of someone else's that you reviewed once. */
export interface PastReview {
  readonly look: Look;
  readonly at: number;
  readonly seconds: number | null;
  readonly verdict: "approved" | "changes_requested" | "commented";
  readonly comments: number;
}

export function emptyWorkNumbers(): WorkNumbers {
  return {
    opened: 0, merged: 0, closed: 0, additions: 0, deletions: 0, merged_after_review: 0, merged_first_try: 0,
    merge_seconds: null, first_review_seconds: null, reviewed: 0, approved: 0, changes_requested: 0,
    commented: 0, code_comments: 0, answer_seconds: null,
  };
}

const inWindow = (at: number | null, from: number, to: number): boolean => at !== null && at >= from && at < to;

function median(samples: number[]): number | null {
  if (samples.length === 0) return null;
  samples.sort((a, b) => a - b);
  return samples[(samples.length - 1) >> 1] ?? null;
}

const countable = (person: Person | null): person is Person =>
  person !== null && !person.is_bot && person.login.toLowerCase() !== "you";

const item = (look: Look, at: number, seconds: number | null, verdict: WorkItem["verdict"]): WorkItem => ({ ...look, at, seconds, verdict });

const byNewest = (a: WorkItem, b: WorkItem): number =>
  b.at - a.at || (a.url < b.url ? -1 : a.url > b.url ? 1 : 0);

const partIndex = (edges: readonly number[], at: number): number =>
  edges.findIndex((from, index) => {
    const to = edges[index + 1];
    return to !== undefined && at >= from && at < to;
  });

function countNumbers(own: readonly PastOwn[], reviewed: readonly PastReview[], from: number, to: number): WorkNumbers {
  const n = emptyWorkNumbers();
  const merges: number[] = [], firsts: number[] = [], answers: number[] = [];
  for (const pr of own) {
    if (inWindow(pr.opened_at, from, to)) n.opened += 1;
    const closed = pr.closed_at;
    if (pr.look.state === "merged" && inWindow(closed, from, to)) {
      n.merged += 1;
      n.additions += pr.look.additions;
      n.deletions += pr.look.deletions;
      if (pr.seconds !== null) merges.push(pr.seconds);
      if (pr.reviewers.length > 0) {
        n.merged_after_review += 1;
        if (pr.verdict === "approved") n.merged_first_try += 1;
      }
    }
    if (pr.look.state === "closed" && inWindow(closed, from, to)) n.closed += 1;
    if (pr.first_review !== null && inWindow(pr.first_review.at, from, to)) firsts.push(pr.first_review.seconds);
  }
  for (const review of reviewed) {
    if (!inWindow(review.at, from, to)) continue;
    n.reviewed += 1;
    n.code_comments += review.comments;
    if (review.verdict === "approved") n.approved += 1;
    else if (review.verdict === "changes_requested") n.changes_requested += 1;
    else n.commented += 1;
    if (review.seconds !== null) answers.push(review.seconds);
  }
  n.merge_seconds = median(merges);
  n.first_review_seconds = median(firsts);
  n.answer_seconds = median(answers);
  return n;
}

function buildParts(span: WorkSpan, own: readonly PastOwn[], reviewed: readonly PastReview[]): WorkPart[] {
  const parts: WorkPart[] = span.edges.slice(0, -1).map((from) => ({ from, merged: 0, reviewed: 0 }));
  for (const pr of own) {
    if (pr.look.state !== "merged" || pr.closed_at === null) continue;
    const part = parts[partIndex(span.edges, pr.closed_at)];
    if (part !== undefined) part.merged += 1;
  }
  for (const review of reviewed) {
    const part = parts[partIndex(span.edges, review.at)];
    if (part !== undefined) part.reviewed += 1;
  }
  return parts;
}

interface RepoAccumulator { readonly owner: string; readonly name: string; merged: number; reviewed: number; readonly samples: number[]; }

function buildRepositories(own: readonly PastOwn[], reviewed: readonly PastReview[], from: number, to: number): WorkRepository[] {
  const map = new Map<string, RepoAccumulator>();
  const get = (look: Look): RepoAccumulator => {
    const key = `${look.owner}/${look.repo}`.toLowerCase();
    let repo = map.get(key);
    if (repo === undefined) {
      repo = { owner: look.owner, name: look.repo, merged: 0, reviewed: 0, samples: [] };
      map.set(key, repo);
    }
    return repo;
  };
  for (const pr of own) {
    if (!inWindow(pr.closed_at, from, to) || pr.look.state !== "merged") continue;
    const repo = get(pr.look);
    repo.merged += 1;
    if (pr.seconds !== null) repo.samples.push(pr.seconds);
  }
  for (const review of reviewed) {
    if (inWindow(review.at, from, to)) get(review.look).reviewed += 1;
  }
  return [...map.values()].map((repo) => ({ owner: repo.owner, name: repo.name, merged: repo.merged, reviewed: repo.reviewed, merge_seconds: median(repo.samples) }))
    .sort((a, b) => b.merged + b.reviewed - (a.merged + a.reviewed) || `${a.owner}/${a.name}`.localeCompare(`${b.owner}/${b.name}`));
}

interface PersonAccumulator { person: Person; reviewed_yours: number; you_reviewed: number; }

function buildPeople(own: readonly PastOwn[], reviewed: readonly PastReview[], from: number, to: number): WorkPerson[] {
  const map = new Map<string, PersonAccumulator>();
  const get = (person: Person): PersonAccumulator => {
    const key = person.login.toLowerCase();
    let found = map.get(key);
    if (found === undefined) {
      found = { person, reviewed_yours: 0, you_reviewed: 0 };
      map.set(key, found);
    } else if (found.person.avatar_url === null && person.avatar_url !== null) {
      found.person = { ...found.person, avatar_url: person.avatar_url };
    }
    return found;
  };
  for (const pr of own) {
    if (pr.first_review === null || !inWindow(pr.first_review.at, from, to)) continue;
    for (const reviewer of pr.reviewers) {
      if (countable(reviewer)) get(reviewer).reviewed_yours += 1;
    }
  }
  for (const review of reviewed) {
    if (inWindow(review.at, from, to) && countable(review.look.author)) get(review.look.author).you_reviewed += 1;
  }
  return [...map.values()].map((entry) => ({ person: entry.person, reviewed_yours: entry.reviewed_yours, you_reviewed: entry.you_reviewed }))
    .sort((a, b) => b.reviewed_yours + b.you_reviewed - (a.reviewed_yours + a.you_reviewed) || a.person.login.toLowerCase().localeCompare(b.person.login.toLowerCase()));
}

export function countWork(own: readonly PastOwn[], reviewed: readonly PastReview[], span: WorkSpan): WorkStats {
  const from = span.edges[0] ?? 0;
  const to = span.edges[span.edges.length - 1] ?? from;
  const merged: WorkItem[] = [];
  for (const pr of own) {
    if (pr.look.state === "merged" && pr.closed_at !== null && inWindow(pr.closed_at, from, to)) merged.push(item(pr.look, pr.closed_at, pr.seconds, pr.verdict));
  }
  merged.sort(byNewest);
  const reviewedItems: WorkItem[] = [];
  for (const review of reviewed) {
    if (inWindow(review.at, from, to)) reviewedItems.push(item(review.look, review.at, review.seconds, review.verdict));
  }
  reviewedItems.sort(byNewest);
  return {
    now: countNumbers(own, reviewed, from, to),
    before: countNumbers(own, reviewed, span.previous_from, from),
    parts: buildParts(span, own, reviewed),
    repositories: buildRepositories(own, reviewed, from, to),
    people: buildPeople(own, reviewed, from, to),
    merged,
    reviewed: reviewedItems,
  };
}
