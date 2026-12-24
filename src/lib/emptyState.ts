import type { SyncStatus } from "@/api/types";

export interface LoadingProgress {
  readonly done: number;
  readonly total: number;
}

export interface LoadingEmptyState {
  readonly kind: "loading";
  readonly progress: LoadingProgress | null;
}

/** Whether an account has neither finished nor failed its first sync yet. */
export function firstSyncRunning(statuses: readonly SyncStatus[]): boolean {
  return statuses.some(
    (status) => status.last_synced_at === null && status.problem === null,
  );
}

/**
 * What a page without rows says while GitHub's answer is still on its way: null
 * when there's nothing to wait for. A sync announces a new inbox before it says
 * that it's over, so an inbox that isn't current yet counts as loading too.
 */
export function loadingEmptyState(
  statuses: readonly SyncStatus[],
  inboxIsCurrent: boolean,
): LoadingEmptyState | null {
  const firstSync = firstSyncRunning(statuses);
  if (inboxIsCurrent && !firstSync) return null;
  const progress =
    statuses.find((status) => status.progress !== null)?.progress ?? null;
  return { kind: "loading", progress };
}
