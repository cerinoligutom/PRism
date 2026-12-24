import { formatShortTime } from "@/lib/format";

export function checkedAgoLabel(since: number, now: number): string {
  const elapsed = Math.max(0, now - since);
  if (elapsed < 60) return "Checked just now";
  return `Checked ${formatShortTime(since, now)} ago`;
}
