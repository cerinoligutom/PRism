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
    expect(loadingEmptyState([])).toBeNull();
    expect(loadingEmptyState([status()])).toBeNull();
    expect(
      loadingEmptyState([status({ last_synced_at: null, problem: "offline" })]),
    ).toBeNull();
  });

  it("reports the loading state and first available progress", () => {
    expect(
      loadingEmptyState([
        status({ last_synced_at: null, progress: null }),
        status({ last_synced_at: null, progress: { done: 12, total: 30 } }),
      ]),
    ).toEqual({ kind: "loading", progress: { done: 12, total: 30 } });
    expect(loadingEmptyState([status({ last_synced_at: null })])).toEqual({
      kind: "loading",
      progress: null,
    });
  });
});
