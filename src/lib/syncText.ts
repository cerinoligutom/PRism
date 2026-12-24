import type { Budget, SyncProblem, SyncStatus } from "@/api/types";
import { joinNames } from "@/lib/asks";
import { formatClock, formatShortTime } from "@/lib/format";
import { detectOs, keychainName, type OsName } from "@/lib/platform";

export interface SyncProblemContext {
  readonly logins?: readonly string[];
  readonly lastSyncedAt?: number | null;
  readonly resetsAt?: number | null;
  readonly os?: OsName;
}

/** The wording for a sync problem, shared by every surface that names one. */
export function syncProblemSentence(
  problem: SyncProblem,
  context: SyncProblemContext = {},
): string {
  switch (problem) {
    case "signed_out": {
      const logins = (context.logins ?? [])
        .map((login) => login.trim())
        .filter((login) => login.length > 0);
      if (logins.length === 0) {
        return "GitHub doesn't accept your sign-in any more.";
      }
      const names = joinNames(logins);
      return logins.length === 1
        ? `GitHub doesn't accept ${names}'s sign-in any more.`
        : `GitHub doesn't accept the sign-ins of ${names} any more.`;
    }
    case "offline": {
      const at = context.lastSyncedAt ?? null;
      return at === null
        ? "You're offline. PRism will try again soon."
        : `You're offline. This is how it was at ${formatClock(at)}.`;
    }
    case "outage":
      return "GitHub has a problem. PRism will try again soon.";
    case "rate_limited": {
      const at = context.resetsAt ?? null;
      return at === null
        ? "GitHub is limiting requests. PRism will try again soon."
        : `GitHub is limiting requests. PRism will continue at ${formatClock(at)}.`;
    }
    case "keychain":
      return `PRism can't read its saved sign-ins from ${keychainName(context.os ?? detectOs())}. Unlock it and PRism will try again.`;
    case "unexpected":
      return "Something went wrong while syncing. PRism will try again soon.";
  }
}

export function formatCountdown(seconds: number): string {
  const total = Math.max(0, Math.floor(seconds));
  if (total < 60) return `${total}s`;
  if (total < 3600) return `${Math.floor(total / 60)}m ${total % 60}s`;
  return `${Math.floor(total / 3600)}h ${Math.floor((total % 3600) / 60)}m`;
}

export function syncAgeLabel(lastSyncedAt: number, now: number): string {
  const elapsed = Math.max(0, Math.floor(now - lastSyncedAt));
  if (elapsed < 5) return "now";
  if (elapsed < 60) return `${elapsed}s ago`;
  return `${formatShortTime(lastSyncedAt, now)} ago`;
}

/** "Synced 20s ago" for an account row. */
export function syncedAgoLabel(lastSyncedAt: number, now: number): string {
  const age = syncAgeLabel(lastSyncedAt, now);
  return age === "now" ? "Synced now" : `Synced ${age}`;
}

/** The line under an account in Settings, the same under Accounts and Sync. */
export function accountStatusText(
  status: SyncStatus | null,
  login: string,
  now: number,
): string {
  if (status === null) return "Not synced yet";
  if (status.problem !== null) {
    return syncProblemSentence(status.problem, {
      logins: [login],
      lastSyncedAt: status.last_synced_at,
      resetsAt: status.budget?.resets_at ?? null,
    });
  }
  if (status.phase === "syncing") {
    return status.progress === null
      ? "Syncing"
      : `Loading ${status.progress.done} of ${status.progress.total}`;
  }
  if (status.last_synced_at === null) return "Not synced yet";
  const synced = syncedAgoLabel(status.last_synced_at, now);
  if (status.next_sync_at === null) return synced;
  return `${synced}, again in ${formatCountdown(status.next_sync_at - now)}`;
}

export function allowancePercent(budget: Budget): number {
  if (budget.limit <= 0) return 0;
  return Math.min(100, Math.max(0, (budget.remaining / budget.limit) * 100));
}

export function isLowAllowance(budget: Budget): boolean {
  if (budget.limit <= 0) return true;
  return budget.remaining / budget.limit < 0.1;
}

export function allowanceText(budget: Budget): string {
  const remaining = new Intl.NumberFormat("en-US").format(budget.remaining);
  const limit = new Intl.NumberFormat("en-US").format(budget.limit);
  return `${remaining} of the ${limit} points GitHub allows an hour are left, until ${formatClock(budget.resets_at)}`;
}

export function unreadableSentence(items: readonly string[]): string {
  const names = items.map((item) => item.replace("#", " #"));
  return `GitHub won't let PRism read ${joinNames(names)}.`;
}
