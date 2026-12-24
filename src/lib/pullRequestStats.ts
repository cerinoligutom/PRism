import type { Stats } from "@/api/types";
import { formatNumber, formatRelativeAgo } from "./format";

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
  readonly tooltip: string;
  readonly participants: Stats["participants"];
}

const DAY = 86_400;
const HOUR = 3_600;
const MINUTE = 60;

/** Compact duration: 2d 4h, 3h, 4m, 38s. */
export function formatDuration(seconds: number): string {
  const total = Math.max(0, Math.floor(seconds));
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
  const last = formatRelativeAgo(stats.last_activity_at, now);
  const ending = last === "now" ? "the last one was just now" : `the last one ${last}`;
  const peopleWord = people === 1 ? "person" : "people";
  const line = `${formatNumber(comments)} ${plural(comments, "comment")} and ${formatNumber(stats.reviews)} ${plural(stats.reviews, "review")} by ${formatNumber(people)} ${peopleWord}, ${ending}`;
  const tooltip = `${formatNumber(stats.thread_comments)} in threads, ${formatNumber(stats.general_comments)} in the discussion, ${formatNumber(stats.review_summaries)} with reviews`;
  return { line, tooltip, participants: stats.participants.slice(0, 6) };
}
