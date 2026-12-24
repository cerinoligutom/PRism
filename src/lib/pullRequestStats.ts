import type { Stats } from "@/api/types";
import {
  DAY,
  formatExactTime,
  formatNumber,
  formatRelativeAgo,
  HOUR,
  MINUTE,
  MONTH,
  WEEK,
  YEAR,
} from "./format";

export interface DurationCell {
  readonly id: "oldest" | "answer" | "first_review";
  readonly value: string;
  readonly words: string;
  readonly tooltip: string;
  readonly old: boolean;
}

export interface ActivitySummary {
  readonly line: string;
  /** The end of the line that is about bots, or an empty string. */
  readonly botText: string;
  readonly tooltip: string;
  readonly participants: Stats["participants"];
}

/** Compact duration: 2d 4h, 12d, 3mo, 2y 7mo, 5y, 3h, 4m, 38s. */
export function formatDuration(seconds: number): string {
  const total = Math.max(0, Math.floor(seconds));
  if (total >= YEAR) {
    const years = Math.floor(total / YEAR);
    const months = Math.min(11, Math.floor((total % YEAR) / MONTH));
    return months > 0 ? `${years}y ${months}mo` : `${years}y`;
  }
  if (total >= 60 * DAY) return `${Math.floor(total / MONTH)}mo`;
  if (total >= WEEK) return `${Math.floor(total / DAY)}d`;
  const days = Math.floor(total / DAY);
  const hours = Math.floor((total % DAY) / HOUR);
  const minutes = Math.floor((total % HOUR) / MINUTE);
  const rest = total % MINUTE;
  if (days > 0) return hours > 0 ? `${days}d ${hours}h` : `${days}d`;
  if (hours > 0) return minutes > 0 ? `${hours}h ${minutes}m` : `${hours}h`;
  if (minutes > 0) return rest > 0 ? `${minutes}m ${rest}s` : `${minutes}m`;
  return `${rest}s`;
}

function plural(count: number, singular: string): string {
  return count === 1 ? singular : `${singular}s`;
}

/** The three durations under the tiles, each only when it has a value. */
export function durationCells(stats: Stats, now: number): readonly DurationCell[] {
  const cells: DurationCell[] = [];
  const oldest = stats.oldest_open_thread_at;
  if (oldest !== null) {
    cells.push({
      id: "oldest",
      value: formatDuration(now - oldest),
      words: "oldest open thread",
      tooltip: `Started ${formatExactTime(oldest)}`,
      old: now - oldest >= WEEK,
    });
  }
  if (stats.response_seconds !== null) {
    cells.push({
      id: "answer",
      value: formatDuration(stats.response_seconds),
      words: "to an answer, median",
      tooltip: "Half of the answers in threads came faster",
      old: false,
    });
  }
  if (stats.first_review_seconds !== null) {
    cells.push({
      id: "first_review",
      value: formatDuration(stats.first_review_seconds),
      words: "to the first review",
      tooltip: "From ready for review until somebody else reviewed it",
      old: false,
    });
  }
  return cells;
}

/** The line under the tiles: participants, comment and review totals, and when. */
export function activitySummary(stats: Stats, now: number): ActivitySummary {
  const comments = stats.thread_comments + stats.general_comments + stats.review_summaries;
  const people = stats.participants.length;
  const written = comments + stats.reviews;
  const only = (written > 0 ? written : stats.bot_comments) === 1;
  const ending =
    stats.last_comment_at === null
      ? ""
      : `, ${only ? "" : "the last one "}${formatRelativeAgo(stats.last_comment_at, now)}`;
  const parts: string[] = [];
  if (comments > 0) parts.push(`${formatNumber(comments)} ${plural(comments, "comment")}`);
  if (stats.reviews > 0) parts.push(`${formatNumber(stats.reviews)} ${plural(stats.reviews, "review")}`);
  let human = parts.join(" and ");
  if (human !== "" && people > 0) {
    human += ` by ${formatNumber(people)} ${people === 1 ? "person" : "people"}`;
  }
  const bots =
    stats.bot_comments > 0
      ? `${formatNumber(stats.bot_comments)} ${stats.bot_comments === 1 ? "comment by a bot" : "comments by bots"}`
      : "";
  let botText = "";
  let line = "";
  if (human !== "") {
    const main = `${human}${ending}`;
    botText = bots === "" ? "" : `, and ${bots}`;
    line = `${main}${botText}`;
  } else if (bots !== "") {
    botText = `${bots}${ending}`;
    line = botText;
  }
  const tooltipParts: string[] = [];
  if (stats.thread_comments > 0) {
    tooltipParts.push(`${formatNumber(stats.thread_comments)} in threads`);
  }
  if (stats.general_comments > 0) {
    tooltipParts.push(`${formatNumber(stats.general_comments)} in the discussion`);
  }
  if (stats.review_summaries > 0) {
    tooltipParts.push(`${formatNumber(stats.review_summaries)} with reviews`);
  }
  const tooltip = tooltipParts.length > 1 ? tooltipParts.join(", ") : "";
  return { line, botText, tooltip, participants: stats.participants.slice(0, 6) };
}
