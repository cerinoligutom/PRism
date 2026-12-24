import type { CheckCounts, ReviewerState, Row, ThreadCounts, Waiting } from "@/api/types";
import { joinNames, strong, text, type AskSegment } from "./asks";
import { formatNumber, formatStatusTime, WEEK } from "./format";
import { HIDDEN_REVIEWER } from "./names";
import type { Tone } from "./tones";

/** The state on GitHub, and the only thing the icon in front of a title says. */
export type StateKind = "open" | "draft" | "queued" | "merged" | "closed";

export interface StateInfo {
  readonly word: string;
  readonly tone: Tone;
}

export const STATE_INFO: Record<StateKind, StateInfo> = {
  open: { word: "Open", tone: "go" },
  draft: { word: "Draft", tone: "quiet" },
  queued: { word: "Queued", tone: "moving" },
  merged: { word: "Merged", tone: "merged" },
  closed: { word: "Closed", tone: "stop" },
};

/** What's going on with it, in the label below the title. */
export type StandingKind =
  | "draft"
  | "ready_for_review"
  | "in_review"
  | "changes_requested"
  | "conflicts"
  | "approved"
  | "ready_to_merge"
  | "queued"
  | "merged"
  | "closed";

export const STANDING_TONE: Record<StandingKind, Tone> = {
  draft: "quiet",
  ready_for_review: "review",
  in_review: "review",
  changes_requested: "stop",
  conflicts: "stop",
  approved: "go",
  ready_to_merge: "go",
  queued: "moving",
  merged: "merged",
  closed: "stop",
};

export type MarkKind =
  | "stop"
  | "go"
  | "almost"
  | "conflicts"
  | "queued"
  | "merged"
  | "review"
  | "draft"
  | "closed";

export interface Standing {
  readonly kind: StandingKind;
  readonly mark: MarkKind;
  readonly word: string;
  readonly tone: Tone;
  readonly at: number | null;
  /** The word and the time as a sentence, such as "Conflicts with main for 2d". */
  readonly label: string;
  /** What an approved one is still missing. */
  readonly gap: string | null;
}

/** How much of it is done. */
export interface Count {
  readonly done: number;
  readonly total: number;
  /** Null while it's neither done nor in the way. */
  readonly tone: Tone | null;
}

export type PartKind =
  | "you"
  | "open"
  | "resolved"
  | "failed"
  | "finished"
  | "running"
  | "left";
export interface Part {
  readonly kind: PartKind;
  readonly count: number;
}

export interface WaitingText {
  readonly before: string;
  readonly at: number | null;
  readonly after: string;
}

const FULL_BAR = 8;

function plural(count: number, one: string, many: string): string {
  return `${formatNumber(count)} ${count === 1 ? one : many}`;
}

function ordinal(value: number): string {
  const rest = value % 100;
  if (rest >= 11 && rest <= 13) return `${value}th`;
  const suffix = ["th", "st", "nd", "rd"][value % 10] ?? "th";
  return `${value}${suffix}`;
}

function gap(row: Row): string | null {
  const { checks } = row;
  if (row.has_conflicts) return `but it conflicts with ${row.base_branch}`;
  if (checks.state === "failed") {
    return checks.failed === 1 ? "but a check failed" : `but ${formatNumber(checks.failed)} checks failed`;
  }
  if (checks.state === "running") return "but the checks are still running";
  if (row.waiting.some((item) => item.kind === "checks")) return "but the checks haven't started yet";
  if (row.asks.some((ask) => ask.kind === "behind")) return `but it's out of date with ${row.base_branch}`;
  if (row.asks.some((ask) => ask.kind === "blocked")) return "but a branch rule blocks the merge";
  if (row.waiting.some((item) => item.kind === "auto_merge")) {
    return "and it merges by itself once everything passes";
  }
  if (row.section === "waiting" && row.waiting.length === 0) {
    return "but GitHub is still working out whether it can be merged";
  }
  return null;
}

function conflictsStanding(row: Row, now: number): Standing {
  const at = row.asks.find((ask) => ask.kind === "conflicts")?.at ?? null;
  const time = at === null ? "" : ` ${formatStatusTime(row.status, at, now)}`;
  return {
    kind: "conflicts",
    mark: "conflicts",
    word: "Conflicts",
    tone: STANDING_TONE.conflicts,
    at,
    label: `Conflicts with ${row.base_branch}${time}`,
    gap: null,
  };
}

/** Everybody who was asked or has answered, without the bots. */
function peopleIn(reviewers: readonly ReviewerState[]): readonly ReviewerState[] {
  return reviewers.filter((state) => state.reviewer.kind !== "bot");
}

function standingWith(row: Row, now: number, ignoreConflicts: boolean): Standing {
  const time = formatStatusTime(row.status, row.status_since, now);
  const make = (
    kind: StandingKind,
    mark: MarkKind,
    word: string,
    label: string,
    at: number = row.status_since,
    left: string | null = null,
  ): Standing => ({ kind, mark, word, tone: STANDING_TONE[kind], at, label, gap: left });
  if (row.status === "merged") return make("merged", "merged", "Merged", `Merged ${time}`);
  if (row.status === "closed") return make("closed", "closed", "Closed", `Closed ${time}`);
  if (row.status === "queued") {
    const word = row.queue === null ? "Queued" : `Queued, ${ordinal(row.queue.position)}`;
    return make("queued", "queued", word, `Queued ${time}`);
  }
  if (row.status === "draft") return make("draft", "draft", "Draft", `Draft ${time}`);
  if (row.has_conflicts && !ignoreConflicts) return conflictsStanding(row, now);
  if (row.status === "changes_requested") {
    return make("changes_requested", "stop", "Changes requested", `Changes requested ${time}`);
  }
  const ready = row.asks.find((ask) => ask.kind === "ready");
  if (ready !== undefined) {
    const readyTime = formatStatusTime(row.status, ready.at, now);
    return make("ready_to_merge", "go", "Ready to merge", `Ready to merge ${readyTime}`, ready.at);
  }
  if (row.status === "approved") {
    const left = gap(row);
    return make("approved", left === null ? "go" : "almost", "Approved", `Approved ${time}`, row.status_since, left);
  }
  const reviewed = peopleIn(row.reviewers).some((state) => state.progress !== "pending");
  return reviewed
    ? make("in_review", "review", "In review", `In review ${time}`)
    : make("ready_for_review", "review", "Ready for review", `Ready for review ${time}`);
}

/** The state on GitHub. */
export function stateKind(row: Pick<Row, "state" | "status">): StateKind {
  if (row.state !== "open") return row.state;
  return row.status === "draft" || row.status === "queued" ? row.status : "open";
}

/** What follows the state of an opened pull request: "for 2d" for a draft, "3h ago" once it's over. */
export function stateTime(row: Row, now: number): string | null {
  const kind = stateKind(row);
  if (kind === "open" || kind === "queued") return null;
  return formatStatusTime(row.status, row.status_since, now);
}

/** The label of a row. */
export function standing(row: Row, now: number): Standing {
  return standingWith(row, now, false);
}

/** The pills of an opened pull request: one, or two while it's open and has conflicts. */
export function standings(row: Row, now: number): readonly Standing[] {
  if (row.state !== "open" || !row.has_conflicts) return [standing(row, now)];
  const own = standingWith(row, now, true);
  const conflicts = conflictsStanding(row, now);
  return row.status === "draft" || row.status === "queued" ? [own, conflicts] : [conflicts, own];
}

/**
 * What stands beside the state of an opened pull request, without repeating it:
 * nothing for one that's over, and the place of one in the merge queue.
 */
export function paneStandings(row: Row, now: number): readonly Standing[] {
  const kind = stateKind(row);
  if (kind === "merged" || kind === "closed") return [];
  const conflicts = row.has_conflicts ? [conflictsStanding(row, now)] : [];
  if (kind === "draft") return conflicts;
  const own = standingWith(row, now, true);
  if (kind === "open") return [...conflicts, own];
  return row.queue === null
    ? conflicts
    : [{ ...own, word: `${ordinal(row.queue.position)} in the queue` }, ...conflicts];
}

/** The label, and the gap behind a comma. */
export function standingText(state: Standing): string {
  return state.gap === null ? state.label : `${state.label}, ${state.gap}`;
}

/** Without the kinds that are 0. */
export function threadParts(threads: ThreadCounts): readonly Part[] {
  const parts: Part[] = [];
  if (threads.needs_you > 0) parts.push({ kind: "you", count: threads.needs_you });
  if (threads.open > 0) parts.push({ kind: "open", count: threads.open });
  if (threads.resolved > 0) parts.push({ kind: "resolved", count: threads.resolved });
  return parts;
}

/** Resolved ones out of all. Null without any. */
export function threadsCount(threads: ThreadCounts): Count | null {
  const total = threads.needs_you + threads.open + threads.resolved;
  if (total === 0) return null;
  const tone = threads.needs_you > 0 ? "talk" : threads.open > 0 ? null : "go";
  return { done: threads.resolved, total, tone };
}

export function threadsLabel(threads: ThreadCounts): string {
  const total = threads.needs_you + threads.open + threads.resolved;
  if (total === 0) return "No threads";
  if (threads.needs_you + threads.open === 0) {
    return total === 1 ? "The only thread is resolved" : `All ${formatNumber(total)} threads are resolved`;
  }
  const parts: string[] = [];
  if (threads.needs_you > 0) parts.push(plural(threads.needs_you, "needs you", "need you"));
  if (threads.open > 0) parts.push(`${formatNumber(threads.open)} open`);
  if (threads.resolved > 0) parts.push(`${formatNumber(threads.resolved)} resolved`);
  return `Threads: ${parts.join(", ")}`;
}

/** 0 to 1. Eight threads or more are 1. */
export function threadsLength(threads: ThreadCounts): number {
  return Math.min(1, (threads.needs_you + threads.open + threads.resolved) / FULL_BAR);
}

/** You first. */
export function orderReviewers(reviewers: readonly ReviewerState[]): readonly ReviewerState[] {
  return [...reviewers].sort((a, b) => Number(b.is_you) - Number(a.is_you));
}

export function reviewerSentence(state: ReviewerState): string {
  const name = state.is_you ? "you" : state.reviewer.name || HIDDEN_REVIEWER.toLowerCase();
  switch (state.progress) {
    case "pending":
      return `${name} ${state.is_you ? "were" : "was"} asked`;
    case "approved":
      return `${name} approved`;
    case "changes_requested":
      return `${name} requested changes`;
    case "commented":
      return `${name} commented`;
    default:
      return `${state.is_you ? "your" : `${name}'s`} review was dismissed`;
  }
}

export function reviewersLabel(reviewers: readonly ReviewerState[]): string {
  if (reviewers.length === 0) return "No reviewers";
  const parts = orderReviewers(reviewers).map(reviewerSentence);
  return `Reviewers: ${parts.join(", ")}`;
}

/** Approvals out of everybody who was asked or has reviewed, without the bots. Null without any. */
export function approvalsCount(reviewers: readonly ReviewerState[]): Count | null {
  const people = peopleIn(reviewers);
  if (people.length === 0) return null;
  const done = people.filter((state) => state.progress === "approved").length;
  const stopped = people.some((state) => state.progress === "changes_requested");
  return { done, total: people.length, tone: stopped ? "stop" : done === people.length ? "go" : null };
}

/** "1 of 3 approved", with the first number as `strong`. */
export function reviewsWords(reviewers: readonly ReviewerState[]): readonly AskSegment[] {
  const people = peopleIn(reviewers);
  if (people.length === 0) return [text(reviewers.length === 0 ? "Nobody was asked" : "Only bots")];
  const total = people.length;
  const count = (progress: ReviewerState["progress"]): number =>
    people.filter((state) => state.progress === progress).length;
  const changes = count("changes_requested");
  if (changes > 0) {
    if (total === 1) return [text("Wants changes")];
    return [strong(formatNumber(changes)), text(changes === 1 ? "wants changes" : "want changes")];
  }
  const approved = count("approved");
  if (approved > 0) {
    if (total === 1) return [text("Approved")];
    return [strong(formatNumber(approved)), text(`of ${formatNumber(total)} approved`)];
  }
  const commented = count("commented");
  if (commented > 0) {
    if (total === 1) return [text("Commented")];
    return [strong(formatNumber(commented)), text(`of ${formatNumber(total)} commented`)];
  }
  if (total === 1) return [text("Not reviewed")];
  return [strong("0"), text(`of ${formatNumber(total)} reviewed`)];
}

/** They're expected, and none has started. */
export function checksStarting(row: Row): boolean {
  return row.checks.state === "none" && row.waiting.some((item) => item.kind === "checks");
}

export function checkParts(checks: CheckCounts): readonly Part[] {
  const parts: Part[] = [];
  if (checks.failed > 0) parts.push({ kind: "failed", count: checks.failed });
  if (checks.passed > 0) {
    parts.push({ kind: checks.state === "running" ? "running" : "finished", count: checks.passed });
  }
  const left = Math.max(0, checks.total - checks.passed - checks.failed);
  if (left > 0) parts.push({ kind: "left", count: left });
  return parts;
}

/** Passed ones out of all. Null without any. */
export function checksCount(checks: CheckCounts): Count | null {
  if (checks.state === "none") return null;
  const tone = checks.state === "failed" ? "stop" : checks.state === "passed" ? "go" : null;
  return { done: checks.passed, total: checks.total, tone };
}

export function checksLabel(checks: CheckCounts, starting = false): string {
  const total = formatNumber(checks.total);
  const one = checks.total === 1;
  switch (checks.state) {
    case "passed":
      return one ? "The check passed" : `All ${total} checks passed`;
    case "failed": {
      const base = one ? "The check failed" : `${formatNumber(checks.failed)} of ${total} checks failed`;
      return checks.running > 0 ? `${base}, ${plural(checks.running, "is still running", "are still running")}` : base;
    }
    case "running":
      return one ? "The check is running" : `${formatNumber(checks.passed + checks.failed)} of ${total} checks finished`;
    default:
      return starting ? "The checks haven't started yet" : "No checks";
  }
}

/** "2 of 31 failed", with the first number as `strong`. */
export function checksWords(checks: CheckCounts, starting = false): readonly AskSegment[] {
  if (checks.state === "none") return [text(starting ? "Not started yet" : "No checks")];
  if (checks.total === 1) return [text(checksLabel(checks, starting))];
  if (checks.state === "failed") {
    return [strong(formatNumber(checks.failed)), text(`of ${formatNumber(checks.total)} failed`)];
  }
  if (checks.state === "running") {
    return [
      strong(formatNumber(checks.passed + checks.failed)),
      text(`of ${formatNumber(checks.total)} finished`),
    ];
  }
  return [text("All"), strong(formatNumber(checks.total)), text("passed")];
}

/** A week or longer ago. */
export function isOld(at: number, now: number): boolean {
  return now - at >= WEEK;
}

function waitingItemText(item: Waiting, row: Row): string {
  switch (item.kind) {
    case "review": {
      const names = joinNames(item.reviewers.map((reviewer) => reviewer.name));
      return names === "" ? "Needs another approval" : `Waiting for ${names}`;
    }
    case "nobody_asked":
      return "Nobody was asked to review it yet";
    case "checks":
      return item.total === 0
        ? "Waiting for the checks to start"
        : `${formatNumber(item.done)} of ${formatNumber(item.total)} checks finished`;
    case "auto_merge":
      return "Merges by itself once everything passes";
    case "maintainer":
      return "A maintainer has to merge it";
    case "queue":
      return `Number ${formatNumber(item.done)} in the merge queue`;
    case "author":
      return `Waiting for ${row.author?.login ?? "the author"} to act on your review`;
    default:
      return "";
  }
}

/** Null when there's nothing to say. */
export function waitingText(row: Row): WaitingText | null {
  if (row.waiting.length === 0) {
    return row.section === "waiting"
      ? { before: "GitHub is still working out whether it can be merged", at: null, after: "" }
      : null;
  }
  const texts = row.waiting.map((item) => waitingItemText(item, row));
  const known = row.waiting.flatMap((item, index) =>
    item.since === null ? [] : [{ index, since: item.since }],
  );
  const oldest = known.reduce(
    (chosen, candidate) => (candidate.since < chosen.since ? candidate : chosen),
    known[0] ?? { index: 0, since: row.status_since },
  );
  const rest = texts.slice(oldest.index + 1);
  return {
    before: texts.slice(0, oldest.index + 1).join(" \u00b7 "),
    at: oldest.since,
    after: rest.join(" \u00b7 "),
  };
}
