import type { WorkSpan } from "@/api/types";
import { formatDay } from "@/lib/format";

export type WorkRange = "week" | "month" | "quarter" | "year";

export interface WorkRangeOption {
  readonly value: WorkRange;
  readonly label: string;
}

export const RANGE_LABELS: Record<WorkRange, string> = {
  week: "7 days",
  month: "30 days",
  quarter: "3 months",
  year: "12 months",
};

export const RANGE_OPTIONS: readonly WorkRangeOption[] = [
  { value: "week", label: RANGE_LABELS.week },
  { value: "month", label: RANGE_LABELS.month },
  { value: "quarter", label: RANGE_LABELS.quarter },
  { value: "year", label: RANGE_LABELS.year },
];

const RANGE_WORDS: Record<WorkRange, string> = {
  week: "the 7 days before",
  month: "the 30 days before",
  quarter: "the 13 weeks before",
  year: "the 12 months before",
};

const WEEKDAY_DAY = new Intl.DateTimeFormat("en-AU", {
  weekday: "short",
  day: "numeric",
});
const WEEKDAY_SHORT = new Intl.DateTimeFormat("en-AU", { weekday: "short" });
const DAY_MONTH = new Intl.DateTimeFormat("en-AU", { day: "numeric", month: "short" });
const MONTH_SHORT = new Intl.DateTimeFormat("en-AU", { month: "short" });
const MONTH_LONG_YEAR = new Intl.DateTimeFormat("en-AU", { month: "long", year: "numeric" });

export function isWorkRange(value: string): value is WorkRange {
  return RANGE_OPTIONS.some((option) => option.value === value);
}

export function rangeLabel(range: WorkRange): string {
  return RANGE_LABELS[range];
}

function localMidnight(year: number, month: number, day: number): number {
  return Math.floor(new Date(year, month, day).getTime() / 1000);
}

/** The start of the local day that `seconds` falls in. */
export function startOfDay(seconds: number): number {
  const date = new Date(seconds * 1000);
  return localMidnight(date.getFullYear(), date.getMonth(), date.getDate());
}

export function workSpan(range: WorkRange, now: number): WorkSpan {
  const date = new Date(now * 1000);
  const year = date.getFullYear();
  const month = date.getMonth();
  const day = date.getDate();

  if (range === "year") {
    const edges: number[] = [];
    for (let index = 0; index <= 12; index += 1) {
      edges.push(localMidnight(year, month - 11 + index, 1));
    }
    return {
      previous_from: localMidnight(year, month - 23, 1),
      edges,
    };
  }

  const parts = range === "week" ? 7 : range === "month" ? 30 : 13;
  const partDays = range === "quarter" ? 7 : 1;
  const totalDays = parts * partDays;
  const lastEdgeOffsets = 1;
  const firstOffset = lastEdgeOffsets - totalDays;
  const edges: number[] = [];
  for (let index = 0; index <= parts; index += 1) {
    edges.push(localMidnight(year, month, day + firstOffset + index * partDays));
  }
  return {
    previous_from: localMidnight(year, month, day + firstOffset - totalDays),
    edges,
  };
}

export function spanSummary(
  range: WorkRange,
  span: WorkSpan,
  now: number,
  compared: boolean,
): string {
  const first = span.edges[0];
  if (first === undefined) return "";
  const base = `${formatDay(first, now)} to today`;
  return compared ? `${base}, compared with ${RANGE_WORDS[range]}` : base;
}

/** The label for a part under a bar, or null when that label is left out. */
export function barLabel(
  range: WorkRange,
  span: WorkSpan,
  index: number,
  now: number,
): string | null {
  const count = span.edges.length - 1;
  const from = span.edges[index];
  if (from === undefined || index < 0 || index >= count) return null;
  if (range === "week") {
    if (index === count - 1) return "Today";
    return WEEKDAY_DAY.format(new Date(from * 1000));
  }
  if (range === "month") {
    if ((count - 1 - index) % 7 !== 0) return null;
    if (index === count - 1) return "Today";
    return formatDay(from, now);
  }
  if (range === "quarter") {
    if ((count - 1 - index) % 3 !== 0) return null;
    return formatDay(from, now);
  }
  return MONTH_SHORT.format(new Date(from * 1000));
}

function dayWords(at: number): string {
  const date = new Date(at * 1000);
  return `${WEEKDAY_SHORT.format(date)} ${DAY_MONTH.format(date)}`;
}

function weekWords(from: number, next: number): string {
  const start = new Date(from * 1000);
  const after = new Date(next * 1000);
  const end = new Date(after.getFullYear(), after.getMonth(), after.getDate() - 1);
  const startMonth = MONTH_SHORT.format(start);
  const endMonth = MONTH_SHORT.format(end);
  if (start.getFullYear() === end.getFullYear() && start.getMonth() === end.getMonth()) {
    return `${start.getDate()} to ${end.getDate()} ${startMonth}`;
  }
  return `${start.getDate()} ${startMonth} to ${end.getDate()} ${endMonth}`;
}

/** The words of a part in a tooltip and in the table for screen readers. */
export function barWords(range: WorkRange, span: WorkSpan, index: number): string {
  const from = span.edges[index];
  const next = span.edges[index + 1];
  if (from === undefined || next === undefined) return "";
  const last = index === span.edges.length - 2;
  let words: string;
  if (range === "week" || range === "month") {
    words = dayWords(from);
  } else if (range === "quarter") {
    words = weekWords(from, next);
  } else {
    words = MONTH_LONG_YEAR.format(new Date(from * 1000));
  }
  if (last && (range === "quarter" || range === "year")) return `${words} so far`;
  return words;
}
