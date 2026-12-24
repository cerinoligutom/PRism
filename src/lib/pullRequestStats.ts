import type { Stats } from "@/api/types";
import {
  DAY,
  formatNumber,
  formatRelativeAgo,
  HOUR,
  MINUTE,
  MONTH,
  WEEK,
  YEAR,
} from "./format";

export interface FactTile {
  readonly id: "threads" | "oldest" | "answer" | "first_review";
  /** Null when the pull request has nothing to measure yet. */
  readonly value: string | null;
  /** A smaller qualifier after the value, such as "of 12 open" or "median". */
  readonly note: string | null;
  /** The tile's label, or why there is no value yet. */
  readonly label: string;
}

export interface ActivitySummary {
  readonly line: string;
  /** The exact part of the line about bots, or an empty string. */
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

/** The four tiles at the top of the pane. */
export function factTiles(stats: Stats, now: number): readonly FactTile[] {
  const openThreads = Math.max(0, stats.threads - stats.threads_resolved);
  const threads: FactTile =
    stats.threads > 0
      ? {
          id: "threads",
          value: formatNumber(openThreads),
          note: `of ${formatNumber(stats.threads)} open`,
          label: "Threads",
        }
      : { id: "threads", value: null, note: null, label: "No threads yet" };
  const oldest: FactTile =
    stats.oldest_open_thread_at !== null
      ? {
          id: "oldest",
          value: formatDuration(now - stats.oldest_open_thread_at),
          note: null,
          label: "Oldest open thread",
        }
      : { id: "oldest", value: null, note: null, label: "Nothing is open" };
  const answer: FactTile =
    stats.response_seconds !== null
      ? {
          id: "answer",
          value: formatDuration(stats.response_seconds),
          note: "median",
          label: "Time to an answer",
        }
      : { id: "answer", value: null, note: null, label: "No answers yet" };
  const firstReview: FactTile =
    stats.first_review_seconds !== null
      ? {
          id: "first_review",
          value: formatDuration(stats.first_review_seconds),
          note: null,
          label: "To the first review",
        }
      : { id: "first_review", value: null, note: null, label: "Not reviewed yet" };
  return [threads, oldest, answer, firstReview];
}

/** The line under the tiles: participants, comment and review totals, and when. */
export function activitySummary(stats: Stats, now: number): ActivitySummary {
  const comments = stats.thread_comments + stats.general_comments + stats.review_summaries;
  const people = stats.participants.length;
  const last = stats.last_comment_at === null ? null : formatRelativeAgo(stats.last_comment_at, now);
  const ending =
    last === null ? "" : last === "now" ? ", the last one was just now" : `, the last one ${last}`;
  const parts: string[] = [];
  if (comments > 0) parts.push(`${formatNumber(comments)} ${plural(comments, "comment")}`);
  if (stats.reviews > 0) parts.push(`${formatNumber(stats.reviews)} ${plural(stats.reviews, "review")}`);
  let human = parts.join(" and ");
  if (human !== "" && people > 0) {
    human += ` by ${formatNumber(people)} ${people === 1 ? "person" : "people"}`;
  }
  const bots =
    stats.bot_comments > 0
      ? `${formatNumber(stats.bot_comments)} ${plural(stats.bot_comments, "comment")} by bots`
      : "";
  let botText = "";
  let line = "";
  if (human !== "") {
    const main = `${human}${ending}`;
    botText = bots === "" ? "" : `, and ${bots}`;
    line = `${main}${botText}`;
  } else if (bots !== "") {
    botText = bots;
    line = `${botText}${ending}`;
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
