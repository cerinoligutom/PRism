import { describe, expect, it } from "vitest";

import type { SyncStatus } from "@/api/types";
import { loadingEmptyState } from "./emptyState";

function status(overrides: Partial<SyncStatus> = {}): SyncStatus {
  return {
    account_id: 1,
    phase: "waiting",
    last_synced_at: 1_000,
    next_sync_at: 1_060,
    progress: null,
    problem: null,
    unreadable: [],
    budget: null,
    ...overrides,
  };
}

describe("loadingEmptyState", () => {
  it("returns null once a sync has completed or failed", () => {
    expect(loadingEmptyState([], true)).toBeNull();
    expect(loadingEmptyState([status()], true)).toBeNull();
    expect(
      loadingEmptyState([status({ last_synced_at: null, problem: "offline" })], true),
    ).toBeNull();
  });

  it("reports the loading state and first available progress", () => {
    expect(
      loadingEmptyState(
        [
          status({ last_synced_at: null, progress: null }),
          status({ last_synced_at: null, progress: { done: 12, total: 30 } }),
        ],
        true,
      ),
    ).toEqual({ kind: "loading", progress: { done: 12, total: 30 } });
    expect(loadingEmptyState([status({ last_synced_at: null })], true)).toEqual({
      kind: "loading",
      progress: null,
    });
  });

  it("keeps loading while the inbox hasn't caught up with an announced change", () => {
    expect(loadingEmptyState([status()], false)).toEqual({
      kind: "loading",
      progress: null,
    });
    expect(
      loadingEmptyState([status({ progress: { done: 4, total: 10 } })], false),
    ).toEqual({ kind: "loading", progress: { done: 4, total: 10 } });
  });
});
