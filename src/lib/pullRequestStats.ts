import type { Person, Row, Stats } from "@/api/types";
import { joinNames } from "./asks";
import {
  durationParts,
  formatDay,
  formatExactTime,
  formatNumber,
  formatRelativeAgo,
  WEEK,
} from "./format";
import type { Tone } from "./tones";

export type PaneStatId =
  | "age"
  | "first_review"
  | "answers"
  | "oldest_thread"
  | "resolved"
  | "comments"
  | "reviews"
  | "people";

export interface PaneStat {
  readonly id: PaneStatId;
  readonly tone: Tone;
  readonly label: string;
  readonly value: string;
  readonly rest: string | null;
  readonly note: string | null;
  readonly tooltip: string;
  readonly old: boolean;
}

export interface PaneStatGroups {
  readonly times: readonly PaneStat[];
  readonly counts: readonly PaneStat[];
}

export interface ReviewVerdicts {
  readonly approved: number;
  readonly changesRequested: number;
  readonly commented: number;
}

export function reviewVerdicts(
  stats: Pick<Stats, "reviews" | "approvals" | "change_requests">,
): ReviewVerdicts {
  return {
    approved: stats.approvals,
    changesRequested: stats.change_requests,
    commented: Math.max(0, stats.reviews - stats.approvals - stats.change_requests),
  };
}

function ageLabel(row: Row): string {
  if (row.state === "merged") return "Merged after";
  if (row.state === "closed") return "Closed after";
  return "Open for";
}

function ageTone(row: Row): Tone {
  if (row.state === "merged") return "merged";
  if (row.state === "closed") return "stop";
  return "go";
}

function ageEndVerb(row: Row): string {
  if (row.state === "merged") return "merged";
  if (row.state === "closed") return "closed";
  return "now";
}

function ageStat(row: Row, now: number): PaneStat {
  const end = row.state === "open" ? now : row.status_since;
  const parts = durationParts(Math.max(0, end - row.opened_at));
  return {
    id: "age",
    tone: ageTone(row),
    label: ageLabel(row),
    value: parts.main,
    rest: parts.rest,
    note: `opened ${formatDay(row.opened_at, now)}`,
    tooltip: `Opened ${formatExactTime(row.opened_at)}, ${ageEndVerb(row)} ${formatExactTime(end)}`,
    old: false,
  };
}

/** "you", the login, or null when GitHub doesn't say who it was. */
function reviewerName(row: Row, person: Person | null): string | null {
  if (person === null || person.login.trim() === "") return null;
  const me = row.reviewers.some(
    (state) =>
      state.is_you &&
      state.reviewer.kind === "person" &&
      state.reviewer.name === person.login,
  );
  return me ? "you" : person.login;
}

function firstReviewStat(row: Row, stats: Stats): PaneStat {
  const base = {
    id: "first_review" as const,
    tone: "review" as const,
    label: "First review",
    old: false,
  };
  if (stats.first_review_seconds === null) {
    return {
      ...base,
      value: "-",
      rest: null,
      note: "nobody yet",
      tooltip: "Counts from ready for review until somebody else reviews it",
    };
  }
  const parts = durationParts(stats.first_review_seconds);
  const name = reviewerName(row, stats.first_review_by);
  return {
    ...base,
    value: parts.main,
    rest: parts.rest,
    note: name === null ? null : `by ${name}`,
    tooltip: `From ready for review until ${name ?? "somebody else"} reviewed it`,
  };
}

function answersStat(stats: Stats): PaneStat | null {
  if (stats.response_seconds === null) return null;
  const parts = durationParts(stats.response_seconds);
  return {
    id: "answers",
    tone: "talk",
    label: "Answers take",
    value: parts.main,
    rest: parts.rest,
    note: "median, in threads",
    tooltip: "Half of the answers in threads came faster",
    old: false,
  };
}

function oldestThreadStat(stats: Stats, now: number): PaneStat | null {
  const oldest = stats.oldest_open_thread_at;
  if (oldest === null) return null;
  const elapsed = Math.max(0, now - oldest);
  const parts = durationParts(elapsed);
  return {
    id: "oldest_thread",
    tone: "review",
    label: "Oldest thread",
    value: parts.main,
    rest: parts.rest,
    note: `open since ${formatDay(oldest, now)}`,
    tooltip: `Started ${formatExactTime(oldest)}`,
    old: now - oldest >= WEEK,
  };
}

function resolvedStat(stats: Stats): PaneStat | null {
  if (stats.threads <= 0) return null;
  const share = `${formatNumber(stats.threads_resolved)} of ${formatNumber(stats.threads)}`;
  return {
    id: "resolved",
    tone: "go",
    label: "Resolved",
    value: formatNumber(Math.floor((stats.threads_resolved / stats.threads) * 100)),
    rest: "%",
    note: stats.threads === 1 ? `${share} thread` : `${share} threads`,
    tooltip: stats.threads === 1 ? `${share} thread is resolved` : `${share} threads are resolved`,
    old: false,
  };
}

function commentsNote(stats: Stats, total: number): string | null {
  if (total === 0) return null;
  if (stats.thread_comments === 0) return "none in threads";
  if (stats.thread_comments === total) return "all in threads";
  return `${formatNumber(stats.thread_comments)} in threads`;
}

function commentsTooltip(stats: Stats): string {
  const parts: string[] = [];
  if (stats.thread_comments > 0) parts.push(`${formatNumber(stats.thread_comments)} in threads`);
  if (stats.general_comments > 0) {
    parts.push(`${formatNumber(stats.general_comments)} in the discussion`);
  }
  if (stats.review_summaries > 0) {
    parts.push(`${formatNumber(stats.review_summaries)} with reviews`);
  }
  const human = parts.join(", ");
  if (stats.bot_comments === 0) return human;
  const bots = `${formatNumber(stats.bot_comments)} by bots`;
  return human === "" ? bots : `${human} and ${bots}`;
}

function commentsStat(stats: Stats): PaneStat {
  const total = stats.thread_comments + stats.general_comments + stats.review_summaries;
  return {
    id: "comments",
    tone: "talk",
    label: "Comments",
    value: formatNumber(total),
    rest: null,
    note: commentsNote(stats, total),
    tooltip: commentsTooltip(stats),
    old: false,
  };
}

function verdictWords(verdicts: ReviewVerdicts): string {
  const parts: string[] = [];
  if (verdicts.approved > 0) parts.push(`${formatNumber(verdicts.approved)} approved`);
  if (verdicts.changesRequested > 0) {
    parts.push(`${formatNumber(verdicts.changesRequested)} requested changes`);
  }
  if (verdicts.commented > 0) parts.push(`${formatNumber(verdicts.commented)} commented`);
  return parts.join(", ");
}

function reviewsStat(stats: Stats): PaneStat {
  return {
    id: "reviews",
    tone: "review",
    label: "Reviews",
    value: formatNumber(stats.reviews),
    rest: null,
    note: null,
    tooltip: verdictWords(reviewVerdicts(stats)),
    old: false,
  };
}

function peopleIn(stats: Stats): readonly Person[] {
  return stats.participants.filter((person) => !person.is_bot);
}

function peopleTooltip(people: readonly Person[]): string {
  const shown = people.slice(0, 12).map((person) => person.login);
  const rest = people.length - shown.length;
  const names = joinNames(shown);
  return rest > 0 ? `${names} and ${formatNumber(rest)} more` : names;
}

function peopleStat(stats: Stats, now: number): PaneStat {
  const people = peopleIn(stats);
  return {
    id: "people",
    tone: "quiet",
    label: "People",
    value: formatNumber(people.length),
    rest: null,
    note:
      people.length === 0 || stats.last_comment_at === null
        ? null
        : `last active ${formatRelativeAgo(stats.last_comment_at, now)}`,
    tooltip: peopleTooltip(people),
    old: false,
  };
}

/** The stats under the gates, with only age before the rest has loaded. */
export function pullRequestStats(
  row: Row,
  stats: Stats | null,
  now: number,
): PaneStatGroups {
  const times: PaneStat[] = [ageStat(row, now)];
  if (stats === null) return { times, counts: [] };
  times.push(firstReviewStat(row, stats));
  const answers = answersStat(stats);
  if (answers !== null) times.push(answers);
  const oldest = oldestThreadStat(stats, now);
  if (oldest !== null) times.push(oldest);
  const counts: PaneStat[] = [];
  const resolved = resolvedStat(stats);
  if (resolved !== null) counts.push(resolved);
  counts.push(commentsStat(stats), reviewsStat(stats), peopleStat(stats, now));
  return { times, counts };
}
