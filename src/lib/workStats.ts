import type {
  HistoryStatus,
  SyncProblem,
  WorkNumbers,
  WorkSpan,
  WorkStats,
} from "@/api/types";
import { durationParts, durationText, formatNumber, percentOf } from "@/lib/format";
import type { Tone } from "@/lib/tones";

export type WorkStatId =
  | "merged"
  | "reviewed"
  | "first_try"
  | "merge_time"
  | "first_review"
  | "answer";

export interface WorkTileChange {
  readonly direction: "up" | "down" | "same";
  readonly amount: string | null;
  readonly from: string | null;
  readonly tone: "better" | "worse" | "even";
  /** What a screen reader says. */
  readonly label: string;
}

export interface WorkTile {
  readonly id: WorkStatId;
  readonly label: string;
  readonly tone: Tone;
  readonly value: string;
  readonly rest: string | null;
  readonly tooltip: string;
  readonly change: WorkTileChange | null;
}

export interface WorkStatInfo {
  readonly label: string;
  readonly tone: Tone;
}

interface StatBehaviour {
  /** Whether a bigger number is better. Fewer merged or reviewed is never worse. */
  readonly more: boolean;
  readonly tooltip: (numbers: WorkNumbers) => string;
}

export const WORK_STAT_IDS: readonly WorkStatId[] = [
  "merged",
  "reviewed",
  "first_try",
  "merge_time",
  "first_review",
  "answer",
];

export const WORK_STATS: Record<WorkStatId, WorkStatInfo> = {
  merged: { label: "Merged", tone: "merged" },
  reviewed: { label: "Reviewed", tone: "review" },
  first_try: { label: "Approved first try", tone: "go" },
  merge_time: { label: "Time to merge", tone: "merged" },
  first_review: { label: "First review after", tone: "moving" },
  answer: { label: "You review after", tone: "talk" },
};

const STAT_BEHAVIOUR: Record<WorkStatId, StatBehaviour> = {
  merged: {
    more: true,
    tooltip: () => "Your pull requests that were merged.",
  },
  reviewed: {
    more: true,
    tooltip: () => "Other people's pull requests you reviewed, each counted once.",
  },
  first_try: {
    more: true,
    tooltip: (numbers) =>
      `${formatNumber(numbers.merged_first_try)} of ${formatNumber(numbers.merged_after_review)} merged ones that someone else had reviewed went through without a request for changes.`,
  },
  merge_time: {
    more: false,
    tooltip: () =>
      "Half of yours were merged faster than this, counted from when they were ready for review.",
  },
  first_review: {
    more: false,
    tooltip: () =>
      "Half of yours got their first review sooner than this, counted from when they were ready for review.",
  },
  answer: {
    more: false,
    tooltip: () =>
      "Half of your reviews came sooner than this, counted from when someone asked you by name.",
  },
};

const ZERO_NUMBERS: WorkNumbers = {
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

export function emptyWorkNumbers(): WorkNumbers {
  return { ...ZERO_NUMBERS };
}

export function emptyWorkStats(span: WorkSpan): WorkStats {
  return {
    now: emptyWorkNumbers(),
    before: emptyWorkNumbers(),
    parts: span.edges.slice(0, -1).map((from) => ({ from, merged: 0, reviewed: 0 })),
    repositories: [],
    people: [],
    merged: [],
    reviewed: [],
  };
}

/** Nothing was opened, merged, closed or reviewed in that time, or none of it is known yet. */
export function isWorkEmpty(stats: WorkStats): boolean {
  return (
    stats.merged.length === 0 &&
    stats.reviewed.length === 0 &&
    stats.now.opened === 0 &&
    stats.now.closed === 0
  );
}

type ValueKind = "count" | "percent" | "duration";

interface StatValue {
  readonly kind: ValueKind;
  readonly raw: number | null;
  readonly value: string;
  readonly rest: string | null;
}

function countValue(raw: number): StatValue {
  return { kind: "count", raw, value: formatNumber(raw), rest: null };
}

function percentValue(numerator: number, denominator: number): StatValue {
  if (denominator <= 0) return { kind: "percent", raw: null, value: "-", rest: null };
  const percent = percentOf(numerator, denominator);
  return { kind: "percent", raw: percent, value: String(percent), rest: "%" };
}

function durationValue(seconds: number | null): StatValue {
  if (seconds === null) return { kind: "duration", raw: null, value: "-", rest: null };
  const parts = durationParts(seconds);
  return { kind: "duration", raw: seconds, value: parts.main, rest: parts.rest };
}

function valueFor(id: WorkStatId, numbers: WorkNumbers): StatValue {
  switch (id) {
    case "merged":
      return countValue(numbers.merged);
    case "reviewed":
      return countValue(numbers.reviewed);
    case "first_try":
      return percentValue(numbers.merged_first_try, numbers.merged_after_review);
    case "merge_time":
      return durationValue(numbers.merge_seconds);
    case "first_review":
      return durationValue(numbers.first_review_seconds);
    case "answer":
      return durationValue(numbers.answer_seconds);
  }
}

function changeTone(id: WorkStatId, direction: "up" | "down"): "better" | "worse" | "even" {
  if (id === "merged" || id === "reviewed") {
    return direction === "up" ? "better" : "even";
  }
  const more = STAT_BEHAVIOUR[id].more;
  const improved = more ? direction === "up" : direction === "down";
  return improved ? "better" : "worse";
}

function changeAmount(
  kind: ValueKind,
  current: number,
  previous: number,
): { readonly amount: string; readonly from: string } {
  const difference = Math.abs(current - previous);
  if (kind === "count") {
    return { amount: formatNumber(difference), from: formatNumber(previous) };
  }
  if (kind === "percent") {
    // From 67% to 82% is 15 points, and 22%.
    const amount = `${formatNumber(difference)} ${difference === 1 ? "point" : "points"}`;
    return { amount, from: `${formatNumber(previous)}%` };
  }
  return {
    amount: durationParts(difference).main,
    from: durationText(previous),
  };
}

function changeFor(
  id: WorkStatId,
  current: StatValue,
  previous: StatValue,
  compared: boolean,
): WorkTileChange | null {
  if (!compared || current.raw === null || previous.raw === null) return null;
  if (current.raw === previous.raw) {
    return { direction: "same", amount: null, from: null, tone: "even", label: "same as before" };
  }
  const direction = current.raw > previous.raw ? "up" : "down";
  const { amount, from } = changeAmount(current.kind, current.raw, previous.raw);
  return {
    direction,
    amount,
    from,
    tone: changeTone(id, direction),
    label: `${direction} ${amount} from ${from}`,
  };
}

export function workTiles(stats: WorkStats, compared: boolean): readonly WorkTile[] {
  return WORK_STAT_IDS.map((id) => {
    const info = WORK_STATS[id];
    const behaviour = STAT_BEHAVIOUR[id];
    const current = valueFor(id, stats.now);
    const previous = valueFor(id, stats.before);
    return {
      id,
      label: info.label,
      tone: info.tone,
      value: current.value,
      rest: current.rest,
      tooltip: behaviour.tooltip(stats.now),
      change: changeFor(id, current, previous, compared),
    };
  });
}

export function chartScale(max: number): readonly number[] {
  if (!Number.isFinite(max) || max <= 0) return [0];
  let magnitude = 1;
  for (;;) {
    for (const mantissa of [1, 2, 5]) {
      const step = mantissa * magnitude;
      const steps = Math.ceil(max / step);
      if (steps <= 4) {
        return Array.from({ length: steps + 1 }, (_, index) => index * step);
      }
    }
    magnitude *= 10;
  }
}

function statusesFor(
  statuses: readonly HistoryStatus[],
  accountId: number | null,
): readonly HistoryStatus[] {
  if (accountId === null) return statuses;
  return statuses.filter((status) => status.account_id === accountId);
}

export function knownSince(
  statuses: readonly HistoryStatus[],
  accountId: number | null,
): number | null {
  const relevant = statusesFor(statuses, accountId);
  if (relevant.length === 0) return null;
  let latest: number | null = null;
  for (const status of relevant) {
    if (status.known_since === null) return null;
    latest = latest === null ? status.known_since : Math.max(latest, status.known_since);
  }
  return latest;
}

export function historyCovered(since: number | null, span: WorkSpan): boolean {
  const first = span.edges[0];
  if (since === null || first === undefined) return false;
  return since <= first;
}

export function historyCompared(since: number | null, span: WorkSpan): boolean {
  if (since === null) return false;
  return since <= span.previous_from;
}

export interface HistoryProgress {
  readonly loading: boolean;
  readonly done: number;
  readonly total: number;
}

export function historyProgress(
  statuses: readonly HistoryStatus[],
  accountId: number | null,
): HistoryProgress {
  let loading = false;
  let done = 0;
  let total = 0;
  for (const status of statusesFor(statuses, accountId)) {
    if (status.progress === null) continue;
    loading = true;
    done += status.progress.done;
    total += status.progress.total;
  }
  return { loading, done, total };
}

const PROBLEM_ORDER: readonly SyncProblem[] = [
  "signed_out",
  "offline",
  "outage",
  "rate_limited",
  "keychain",
  "unexpected",
];

export function historyProblem(
  statuses: readonly HistoryStatus[],
  accountId: number | null,
): SyncProblem | null {
  const relevant = statusesFor(statuses, accountId);
  for (const problem of PROBLEM_ORDER) {
    if (relevant.some((status) => status.problem === problem)) return problem;
  }
  return null;
}
