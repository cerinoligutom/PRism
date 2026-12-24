import { describe, expect, it } from "vitest";

import { pullRequestStats } from "./pullRequestStats";
import {
  sampleRow,
  sampleStandingRow,
  sampleStandings,
  sampleStats,
} from "./guideSample";
import { standing, STATE_INFO, stateKind } from "./signals";
import { GUIDE_PANE_STATS, GUIDE_STANDING_ORDER } from "./guide";

const NOW = 1_000_000;

describe("guide sample row", () => {
  it("is a complete row for acme/web #482", () => {
    const row = sampleRow(NOW);
    expect(row.owner).toBe("acme");
    expect(row.repo).toBe("web");
    expect(row.number).toBe(482);
    expect(row.title).toBe("Cache GraphQL answers by cursor pair");
    expect(row.is_yours).toBe(true);
    expect(row.labels).toEqual([{ name: "performance", color: "8b5cf6" }]);
    expect(row.opened_at).toBe(NOW - 3 * 86_400);
    expect(row.status).toBe("changes_requested");
    expect(row.status_since).toBe(NOW - 4 * 3600);
    expect(row.threads).toEqual({ needs_you: 3, open: 2, resolved: 7 });
    expect(row.reviewers.map((state) => [state.reviewer.name, state.progress])).toEqual([
      ["ben-okafor", "changes_requested"],
      ["chi", "commented"],
      ["farah-h", "pending"],
    ]);
    expect(row.checks).toEqual({
      state: "passed",
      total: 12,
      passed: 12,
      failed: 0,
      running: 0,
    });
    expect(row.additions).toBe(847);
    expect(row.deletions).toBe(203);
    expect(row.changed_files).toBe(12);
    expect(row.asks).toHaveLength(2);
    expect(row.asks[0]).toMatchObject({
      kind: "reply",
      at: NOW - 4 * 3600,
      is_new: true,
      path: "src/sync/worker.rs",
      line: 142,
      excerpt: "That works for the first page, but what happens when the batch is retried after a 502?",
    });
    expect(row.asks[0]?.person?.login).toBe("ben-okafor");
    expect(row.asks[1]).toMatchObject({
      kind: "mention",
      at: NOW - 6 * 3600,
      is_new: true,
      path: "src/sync/scheduler.rs",
      line: 88,
      excerpt: "@you can you confirm that the interval is also used while backing off?",
    });
    expect(row.asks[1]?.person?.login).toBe("chi");
    expect(row.is_new).toBe(true);
  });

  it("moves with now", () => {
    const later = sampleRow(NOW + 3600);
    expect(later.opened_at).toBe(NOW + 3600 - 3 * 86_400);
    expect(later.asks[0]?.at).toBe(NOW + 3600 - 4 * 3600);
  });

  it("gives every state kind its GitHub state", () => {
    const row = sampleRow(NOW);
    expect(stateKind(row)).toBe("open");
    expect(STATE_INFO[stateKind(row)].word).toBe("Open");
  });
});

describe("guide sample labels", () => {
  it("stands in the kind each sample says", () => {
    const standings = sampleStandings(NOW);
    for (const kind of GUIDE_STANDING_ORDER) {
      const merged = { ...sampleRow(NOW), ...standings[kind] };
      expect(standing(merged, NOW).kind).toBe(kind);
      expect(standing(sampleStandingRow(kind, NOW), NOW).kind).toBe(kind);
    }
  });

  it("has a sample stat for every kind in the map", () => {
    const groups = pullRequestStats(sampleRow(NOW), sampleStats(NOW), NOW);
    const ids = [...groups.times, ...groups.counts].map((stat) => stat.id);
    expect(new Set(ids)).toEqual(new Set(Object.keys(GUIDE_PANE_STATS)));
  });
});
