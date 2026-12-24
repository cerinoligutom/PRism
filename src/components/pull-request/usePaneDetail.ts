import { computed, onBeforeUnmount, onMounted, ref, watch, type ComputedRef, type Ref } from "vue";

import { backend } from "@/api";
import type { PullRequestDetail, PullRequestKey, Row } from "@/api/types";
import { sameKey } from "@/lib/keys";

export type PaneError = "not_found" | "failed";

export interface PaneDetailOptions {
  readonly getKey: () => PullRequestKey;
  readonly getRow: () => Row | null;
  readonly onLoaded: (detail: PullRequestDetail) => void;
}

export interface PaneDetailController {
  readonly detail: Ref<PullRequestDetail | null>;
  readonly error: Ref<PaneError | null>;
  readonly showSkeleton: Ref<boolean>;
  readonly shownRow: ComputedRef<Row | null>;
  readonly newCommentIds: Ref<ReadonlySet<string>>;
  load(initial: boolean): Promise<void>;
  retry(): Promise<void>;
}

function errorKind(value: unknown): string | null {
  if (typeof value !== "object" || value === null) return null;
  if (!("kind" in value)) return null;
  const kind = value.kind;
  return typeof kind === "string" ? kind : null;
}

/** Loads the detail pane's data, serialises reloads and keeps the skeleton honest. */
export function usePaneDetail(options: PaneDetailOptions): PaneDetailController {
  const detail = ref<PullRequestDetail | null>(null);
  const error = ref<PaneError | null>(null);
  const showSkeleton = ref(false);
  const lastRow = ref<Row | null>(options.getRow());
  const newCommentIds = ref<ReadonlySet<string>>(new Set());

  let disposed = false;
  let inFlight = false;
  let pendingReload = false;
  let requestToken = 0;
  let skeletonTimer: number | null = null;
  let refreshStarted = false;
  let queueRefresh = false;
  let unsubscribe: (() => void) | null = null;

  watch(
    () => options.getRow(),
    (row) => {
      if (row !== null) lastRow.value = row;
    },
  );

  const shownRow = computed<Row | null>(
    () => detail.value?.row ?? options.getRow() ?? lastRow.value,
  );

  function startSkeletonTimer(): void {
    if (skeletonTimer !== null || detail.value !== null) return;
    skeletonTimer = window.setTimeout(() => {
      skeletonTimer = null;
      if (!disposed && detail.value === null && error.value === null) showSkeleton.value = true;
    }, 200);
  }

  function clearSkeleton(): void {
    if (skeletonTimer !== null) {
      window.clearTimeout(skeletonTimer);
      skeletonTimer = null;
    }
    showSkeleton.value = false;
  }

  function recordNewComments(next: PullRequestDetail): void {
    const current = new Set(newCommentIds.value);
    let changed = false;
    const add = (comment: { id: string; is_new: boolean }): void => {
      if (comment.is_new && !current.has(comment.id)) {
        current.add(comment.id);
        changed = true;
      }
    };
    for (const thread of next.threads) thread.comments.forEach(add);
    for (const entry of next.stream) add(entry.comment);
    if (changed) newCommentIds.value = current;
  }

  async function refreshInBackground(): Promise<void> {
    if (typeof backend.refreshPullRequest !== "function") return;
    try {
      await backend.refreshPullRequest(options.getKey());
    } catch {
      // The stored copy is still useful; the next open tries again.
    }
  }

  async function load(initial: boolean): Promise<void> {
    if (disposed) return;
    if (inFlight) {
      pendingReload = true;
      return;
    }
    inFlight = true;
    const token = ++requestToken;
    if (initial && detail.value === null && error.value === null) startSkeletonTimer();
    try {
      const next = await backend.getPullRequest(options.getKey());
      if (disposed || token !== requestToken) return;
      if (!sameKey(next.row.key, options.getKey())) return;
      detail.value = next;
      error.value = null;
      clearSkeleton();
      recordNewComments(next);
      if (!refreshStarted) queueRefresh = true;
      options.onLoaded(next);
    } catch (caught) {
      if (disposed || token !== requestToken) return;
      if (errorKind(caught) === "not_found") {
        detail.value = null;
        error.value = "not_found";
        clearSkeleton();
      } else if (detail.value === null) {
        error.value = "failed";
        clearSkeleton();
      }
    } finally {
      inFlight = false;
      if (pendingReload && !disposed) {
        pendingReload = false;
        void load(false);
      } else if (queueRefresh && !disposed) {
        queueRefresh = false;
        refreshStarted = true;
        void refreshInBackground();
      }
    }
  }

  async function retry(): Promise<void> {
    error.value = null;
    showSkeleton.value = false;
    startSkeletonTimer();
    await load(true);
  }

  function onInboxChanged(): void {
    void load(false);
  }

  onMounted(() => {
    if (typeof backend.on === "function") {
      unsubscribe = backend.on("inbox-changed", onInboxChanged);
    }
    void load(true);
  });

  onBeforeUnmount(() => {
    disposed = true;
    unsubscribe?.();
    unsubscribe = null;
    clearSkeleton();
  });

  return { detail, error, showSkeleton, shownRow, newCommentIds, load, retry };
}
