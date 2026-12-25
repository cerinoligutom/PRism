import type { Status } from "@/api/types";

export const MINUTE = 60;
export const HOUR = 60 * MINUTE;
export const DAY = 24 * HOUR;
export const WEEK = 7 * DAY;
export const MONTH = 30 * DAY;
export const YEAR = 365 * DAY;

export function nowSeconds(): number {
  return Math.floor(Date.now() / 1000);
}

/**
 * Short relative time: `now`, `38m`, `4h`, `2d`, `3w`, `5mo`, `2y`.
 */
export function formatShortTime(unixSeconds: number, now: number = nowSeconds()): string {
  const elapsed = Math.max(0, now - unixSeconds);
  if (elapsed < MINUTE) return "now";
  if (elapsed < HOUR) return `${Math.floor(elapsed / MINUTE)}m`;
  if (elapsed < DAY) return `${Math.floor(elapsed / HOUR)}h`;
  if (elapsed < WEEK) return `${Math.floor(elapsed / DAY)}d`;
  if (elapsed < MONTH) return `${Math.floor(elapsed / WEEK)}w`;
  if (elapsed < YEAR) return `${Math.floor(elapsed / MONTH)}mo`;
  return `${Math.floor(elapsed / YEAR)}y`;
}

/** Relative time with `ago`, for places that read as a sentence. */
export function formatRelativeAgo(
  unixSeconds: number | null,
  nowS: number = nowSeconds(),
): string {
  if (unixSeconds === null) return "-";
  const short = formatShortTime(unixSeconds, nowS);
  return short === "now" ? "just now" : `${short} ago`;
}

/** Status age: open states read "for 4h"; merged and closed read "4h ago". */
export function formatStatusTime(
  status: Status,
  since: number,
  now: number = nowSeconds(),
): string {
  const short = formatShortTime(since, now);
  if (short === "now" || status === "merged" || status === "closed") {
    return formatRelativeAgo(since, now);
  }
  return `for ${short}`;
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

export interface DurationParts {
  readonly main: string;
  /** The smaller unit behind it, such as the "4h" of "2d 4h". */
  readonly rest: string | null;
}

/** The same in its two units, to show the second one smaller. Seconds behind minutes are left out. */
export function durationParts(seconds: number): DurationParts {
  const [main = "", second = null] = formatDuration(seconds).split(" ");
  return { main, rest: second !== null && second.endsWith("s") ? null : second };
}

/** Both units in one text, such as "2d 4h", and also without seconds behind minutes. */
export function durationText(seconds: number): string {
  const { main, rest } = durationParts(seconds);
  return rest === null ? main : `${main} ${rest}`;
}

const NUMBER_FORMAT = new Intl.NumberFormat("en-US");

/** A whole number with commas, such as `1,290`. */
export function formatNumber(value: number): string {
  return NUMBER_FORMAT.format(value);
}

/** To the nearest, but 0 and 100 only for none and all. */
export function percentOf(part: number, whole: number): number {
  if (part <= 0) return 0;
  if (part >= whole) return 100;
  return Math.min(99, Math.max(1, Math.round((part / whole) * 100)));
}

/** How many files it changes, such as "12 files". */
export function formatFiles(count: number): string {
  return `${formatNumber(count)} ${count === 1 ? "file" : "files"}`;
}

/** Exact local date and time, for tooltips. */
export function formatExactTime(unixSeconds: number): string {
  return new Intl.DateTimeFormat("en-AU", {
    dateStyle: "medium",
    timeStyle: "short",
  }).format(new Date(unixSeconds * 1000));
}

/** A local day, with the year when it isn't this one: "22 Dec" or "22 Dec 2025". */
export function formatDay(unixSeconds: number, now: number = nowSeconds()): string {
  const date = new Date(unixSeconds * 1000);
  const thisYear = date.getFullYear() === new Date(now * 1000).getFullYear();
  return new Intl.DateTimeFormat("en-AU", {
    day: "numeric",
    month: "short",
    year: thisYear ? undefined : "numeric",
  }).format(date);
}

/** Local wall clock as `HH:MM`. */
export function formatClock(unixSeconds: number): string {
  const date = new Date(unixSeconds * 1000);
  const hours = String(date.getHours()).padStart(2, "0");
  const minutes = String(date.getMinutes()).padStart(2, "0");
  return `${hours}:${minutes}`;
}

/** Login to two-letter initials. */
export function initials(login: string): string {
  if (login.length === 0) return "?";
  const cleaned = login.replace(/^[-_]+|[-_]+$/g, "");
  const parts = cleaned.split(/[-_]+/).filter((part) => part.length > 0);
  if (parts.length === 0) return login.slice(0, 2).toUpperCase();
  if (parts.length === 1) return (parts[0] ?? "").slice(0, 2).toUpperCase();
  const first = (parts[0] ?? "").slice(0, 1);
  const last = (parts[parts.length - 1] ?? "").slice(0, 1);
  return `${first}${last}`.toUpperCase();
}

/** Deterministic avatar palette slot for a login. */
export function avatarSeed(login: string): string {
  let hash = 0;
  for (let i = 0; i < login.length; i += 1) {
    hash = (hash * 31 + login.charCodeAt(i)) | 0;
  }
  const slot = (Math.abs(hash) % 8) + 1;
  return `av-${slot}`;
}
