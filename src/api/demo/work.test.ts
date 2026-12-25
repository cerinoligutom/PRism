import { describe, expect, it } from "vitest";

import type { WorkSpan } from "../types";
import { workSpan, type WorkRange } from "@/lib/workSpan";
import { emptyWorkNumbers } from "@/lib/workStats";
import { createDemoBackend } from "./index";
import { createDemoState } from "./scenarios";
import { historyStatuses, workStats } from "./work";

const NOW = Math.floor(new Date(2026, 11, 24, 12, 0).getTime() / 1000);
const MORNING = Math.floor(new Date(2026, 11, 24, 6, 0).getTime() / 1000);
const RANGES: readonly WorkRange[] = ["week", "month", "quarter", "year"];

function expectSums(stats: ReturnType<typeof workStats>, span: WorkSpan): void {
  expect(stats.parts).toHaveLength(span.edges.length - 1);
  stats.parts.forEach((part, index) => expect(part.from).toBe(span.edges[index]));
  expect(stats.parts.reduce((sum, part) => sum + part.merged, 0)).toBe(stats.now.merged);
  expect(stats.parts.reduce((sum, part) => sum + part.reviewed, 0)).toBe(stats.now.reviewed);
  expect(stats.merged).toHaveLength(stats.now.merged);
  expect(stats.reviewed).toHaveLength(stats.now.reviewed);
  expect(stats.now.approved + stats.now.changes_requested + stats.now.commented).toBe(stats.now.reviewed);
  expect(stats.now.merged_first_try).toBeLessThanOrEqual(stats.now.merged_after_review);
  expect(stats.now.merged_after_review).toBeLessThanOrEqual(stats.now.merged);
  expect(stats.repositories.reduce((sum, repo) => sum + repo.merged, 0)).toBe(stats.now.merged);
  expect(stats.repositories.reduce((sum, repo) => sum + repo.reviewed, 0)).toBe(stats.now.reviewed);
}

describe("demo work stats", () => {
  it("keeps every total, part, verdict and list adding up for all ranges and accounts", () => {
    const state = createDemoState("two-accounts", NOW);
    for (const range of RANGES) {
      const span = workSpan(range, NOW);
      for (const accountId of [1, 2, null] as const) {
        const stats = workStats(state, accountId, span);
        expectSums(stats, span);
        expect(stats.merged.every((item) => item.state === "merged")).toBe(true);
        expect(stats.merged.every((item) => item.url.includes("/pull/"))).toBe(true);
        expect(stats.people.every((person) => !person.person.is_bot)).toBe(true);
        expect(stats.people.every((person) => person.person.login !== "you")).toBe(true);
      }
    }
  });

  it("has about 20 merged and 40 reviewed a month for the first account and a third for the second", () => {
    const state = createDemoState("two-accounts", NOW);
    const span = workSpan("month", NOW);
    const first = workStats(state, 1, span);
    const second = workStats(state, 2, span);
    expect(first.now.merged).toBeGreaterThanOrEqual(10);
    expect(first.now.merged).toBeLessThanOrEqual(35);
    expect(first.now.reviewed).toBeGreaterThanOrEqual(20);
    expect(first.now.reviewed).toBeLessThanOrEqual(70);
    expect(second.now.merged).toBeGreaterThan(0);
    expect(second.now.merged).toBeLessThanOrEqual(Math.ceil(first.now.merged / 2));
    expect(second.now.reviewed).toBeGreaterThan(0);
    expect(second.now.reviewed).toBeLessThanOrEqual(Math.ceil(first.now.reviewed / 2));
  });

  it("uses at least 30 different real-looking titles", () => {
    const state = createDemoState("default", NOW);
    const stats = workStats(state, 1, workSpan("year", NOW));
    const titles = new Set([...stats.merged, ...stats.reviewed].map((item) => item.title));
    expect(titles.size).toBeGreaterThanOrEqual(30);
  });

  it("is always the same for the same day", async () => {
    const span = workSpan("month", NOW);
    const first = workStats(createDemoState("default", NOW), 1, span);
    const second = workStats(createDemoState("default", NOW), 1, span);
    expect(first).toEqual(second);
    const firstBackend = createDemoBackend("default");
    const secondBackend = createDemoBackend("default");
    expect(await firstBackend.getWorkStats(1, span)).toEqual(await secondBackend.getWorkStats(1, span));
  });

  it("leaves out anything after now", () => {
    const state = createDemoState("default", MORNING);
    for (const range of RANGES) {
      const span = workSpan(range, MORNING);
      for (const accountId of [1, 2, null] as const) {
        const stats = workStats(state, accountId, span);
        expect(stats.merged.every((item) => item.at <= MORNING)).toBe(true);
        expect(stats.reviewed.every((item) => item.at <= MORNING)).toBe(true);
      }
    }
  });

  it("counts an open pull request of yours as opened", () => {
    const state = createDemoState("default", NOW);
    const row = state.rows.find((entry) => entry.is_yours && entry.state === "open");
    if (row === undefined) throw new Error("missing open own row");
    const open = { ...row, state: "open" as const, opened_at: NOW - 3600, closed_at: null };
    const span = workSpan("week", NOW);
    const without = workStats({ ...state, rows: [], archived: [] }, 1, span);
    const withRow = workStats({ ...state, rows: [open], archived: [] }, 1, span);
    expect(withRow.now.opened).toBe(without.now.opened + 1);
  });

  it("includes the demo's own merged and closed pull requests", () => {
    const state = createDemoState("default", NOW);
    const stats = workStats(state, 1, workSpan("month", NOW));
    expect(stats.merged.some((item) => item.owner === "acme" && item.repo === "web" && item.number === 450)).toBe(true);
    expect(stats.now.closed).toBeGreaterThanOrEqual(1);
    expect(stats.merged.some((item) => item.title === "Add the release notes script")).toBe(true);
  });

  it("is empty for empty, new and quiet with a complete status", () => {
    for (const scenario of ["empty", "quiet"] as const) {
      const state = createDemoState(scenario, NOW);
      for (const range of RANGES) {
        const span = workSpan(range, NOW);
        const stats = workStats(state, null, span);
        expect(stats.now).toEqual(emptyWorkNumbers());
        expect(stats.before).toEqual(emptyWorkNumbers());
        expect(stats.merged).toEqual([]);
        expect(stats.reviewed).toEqual([]);
        expect(stats.parts.every((part) => part.merged === 0 && part.reviewed === 0)).toBe(true);
      }
      const statuses = historyStatuses(state, null);
      expect(statuses.length).toBeGreaterThan(0);
      expect(statuses.every((status) => status.known_since === 0 && status.problem === null)).toBe(true);
    }
    const fresh = createDemoState("new", NOW);
    expect(historyStatuses(fresh, null)).toEqual([]);
    expect(workStats(fresh, null, workSpan("month", NOW)).now.merged).toBe(0);
  });

  it("gives first-sync its loading progress and known_since", () => {
    const state = createDemoState("first-sync", NOW);
    const statuses = historyStatuses(state, null);
    expect(statuses).toHaveLength(1);
    expect(statuses[0]).toMatchObject({ progress: { done: 120, total: 525 }, problem: null });
    expect(statuses[0]?.known_since).toBe(NOW - 12 * 86_400);
  });

  it.each([
    ["offline", "offline"],
    ["outage", "outage"],
    ["limited", "rate_limited"],
    ["signed-out", "signed_out"],
    ["keychain", "keychain"],
    ["unexpected", "unexpected"],
  ] as const)("puts %s's problem in the history status", (scenario, problem) => {
    const state = createDemoState(scenario, NOW);
    const statuses = historyStatuses(state, 100);
    expect(statuses[0]?.problem).toBe(problem);
    expect(statuses[0]?.known_since).toBeNull();
  });

  it("gives a default status its known_since once loaded", () => {
    const state = createDemoState("default", NOW);
    expect(historyStatuses(state, null)[0]?.known_since).toBeNull();
    expect(historyStatuses(state, 1234)[0]?.known_since).toBe(1234);
  });

  it("sums both accounts when all are chosen", () => {
    const state = createDemoState("two-accounts", NOW);
    const span = workSpan("month", NOW);
    const first = workStats(state, 1, span);
    const second = workStats(state, 2, span);
    const all = workStats(state, null, span);
    expect(all.now.merged).toBe(first.now.merged + second.now.merged);
    expect(all.now.reviewed).toBe(first.now.reviewed + second.now.reviewed);
  });
});
