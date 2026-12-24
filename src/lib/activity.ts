import type { ActivityItem } from "@/api/types";
import { keyText } from "@/lib/keys";

export type ActivityFilter = "all" | "needs_you";

export interface ActivityDayGroup {
  readonly key: string;
  readonly label: string;
  readonly items: readonly ActivityItem[];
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
  return items.slice().sort((a, b) => b.noticed_at - a.noticed_at);
}

export function groupActivity(
  items: readonly ActivityItem[],
  nowSeconds: number,
): ActivityDayGroup[] {
  const groups: Array<{ key: string; label: string; items: ActivityItem[] }> = [];
  for (const item of items) {
    const key = activityDayKey(item.noticed_at);
    const current = groups[groups.length - 1];
    if (current !== undefined && current.key === key) {
      current.items.push(item);
      continue;
    }
    groups.push({
      key,
      label: dayLabel(item.noticed_at, nowSeconds),
      items: [item],
    });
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

export function activityEmptyText(
  forAccount: readonly ActivityItem[],
  filtered: readonly ActivityItem[],
): string {
  if (filtered.length > 0) return "";
  return forAccount.length === 0
    ? "Nothing has needed you yet."
    : "Nothing needs you now.";
}

export function msUntilNextMidnight(nowMs: number): number {
  const next = new Date(nowMs);
  next.setHours(24, 0, 0, 0);
  return Math.max(1, next.getTime() - nowMs);
}

export function activityItemKey(item: ActivityItem): string {
  return `${keyText(item.pull_request)}:${item.ask.key}:${item.noticed_at}`;
}
