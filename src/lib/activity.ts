import type { ActivityItem } from "@/api/types";
import { keyText } from "@/lib/keys";

export type ActivityFilter = "all" | "needs_you";

export interface ActivityRun {
  readonly key: string;
  readonly items: readonly ActivityItem[];
}

export interface ActivityDayGroup {
  readonly key: string;
  readonly label: string;
  readonly runs: readonly ActivityRun[];
}

const DAY_MS = 86_400_000;

function dayNumber(date: Date): number {
  return Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()) / DAY_MS;
}

export function activityDayKey(unixSeconds: number): string {
  const date = new Date(unixSeconds * 1000);
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${date.getFullYear()}-${month}-${day}`;
}

export function dayLabel(unixSeconds: number, nowSeconds: number): string {
  const date = new Date(unixSeconds * 1000);
  const now = new Date(nowSeconds * 1000);
  const difference = dayNumber(now) - dayNumber(date);
  if (difference === 0) return "Today";
  if (difference === 1) return "Yesterday";
  const otherYear = date.getFullYear() !== now.getFullYear();
  const weekday = new Intl.DateTimeFormat("en-AU", { weekday: "long" }).format(date);
  const day = new Intl.DateTimeFormat("en-AU", {
    day: "numeric",
    month: "long",
    ...(otherYear ? { year: "numeric" } : {}),
  }).format(date);
  return `${weekday}, ${day}`;
}

export function sortActivity(items: readonly ActivityItem[]): ActivityItem[] {
  return items.slice().sort((a, b) => b.ask.at - a.ask.at);
}

function samePullRequest(a: ActivityItem, b: ActivityItem): boolean {
  return (
    a.pull_request.account_id === b.pull_request.account_id &&
    a.pull_request.id === b.pull_request.id
  );
}

interface MutableRun {
  key: string;
  items: ActivityItem[];
}

interface MutableDayGroup {
  key: string;
  label: string;
  runs: MutableRun[];
}

export function groupActivity(
  items: readonly ActivityItem[],
  nowSeconds: number,
): ActivityDayGroup[] {
  const groups: MutableDayGroup[] = [];
  for (const item of items) {
    const key = activityDayKey(item.ask.at);
    let group = groups[groups.length - 1];
    if (group === undefined || group.key !== key) {
      group = {
        key,
        label: dayLabel(item.ask.at, nowSeconds),
        runs: [],
      };
      groups.push(group);
    }
    const lastRun = group.runs[group.runs.length - 1];
    const first = lastRun?.items[0];
    if (lastRun !== undefined && first !== undefined && samePullRequest(first, item)) {
      lastRun.items.push(item);
      continue;
    }
    group.runs.push({ key: activityItemKey(item), items: [item] });
  }
  return groups;
}

export function filterActivity(
  items: readonly ActivityItem[],
  filter: ActivityFilter,
  selectedAccountId: number | null,
): ActivityItem[] {
  return items.filter((item) => {
    if (
      selectedAccountId !== null &&
      item.pull_request.account_id !== selectedAccountId
    ) {
      return false;
    }
    if (filter === "needs_you" && item.state === "over") return false;
    return true;
  });
}

export interface ActivityEmpty {
  readonly title: string;
  readonly text?: string;
}

export function activityEmpty(
  forAccount: readonly ActivityItem[],
  filtered: readonly ActivityItem[],
): ActivityEmpty | null {
  if (filtered.length > 0) return null;
  return forAccount.length === 0
    ? {
        title: "Nothing has needed you yet",
        text: "What people ask of you shows up here, newest first.",
      }
    : { title: "Nothing needs you now" };
}

export function msUntilNextMidnight(nowMs: number): number {
  const next = new Date(nowMs);
  next.setHours(24, 0, 0, 0);
  return Math.max(1, next.getTime() - nowMs);
}

export function activityItemKey(item: ActivityItem): string {
  return `${keyText(item.pull_request)}:${item.ask.key}`;
}
