import type { SyncStatus } from "@/api/types";

export interface LoadingProgress {
  readonly done: number;
  readonly total: number;
}

export interface LoadingEmptyState {
  readonly kind: "loading";
  readonly progress: LoadingProgress | null;
}

/** The first-sync loading state shared by the inbox and the lists. */
export function loadingEmptyState(
  statuses: readonly SyncStatus[],
): LoadingEmptyState | null {
  const loading = statuses.find(
    (status) => status.last_synced_at === null && status.problem === null,
  );
  if (loading === undefined) return null;
  const progress =
    statuses.find((status) => status.progress !== null)?.progress ?? null;
  return { kind: "loading", progress };
}
