import { emptyWorkStats } from "@/lib/workStats";
import type { HistoryStatus, SyncProblem, WorkSpan, WorkStats } from "../types";
import type { DemoState, ScenarioName } from "./scenarios";
import { countWork, type PastOwn, type PastReview } from "./workCount";
import { demoRowEntries, generatedWork } from "./workData";

const NO_WORK_SCENARIOS: ReadonlySet<ScenarioName> = new Set(["empty", "new", "quiet"]);

const HISTORY_PROBLEMS: Partial<Record<ScenarioName, SyncProblem>> = {
  offline: "offline", outage: "outage", limited: "rate_limited",
  "signed-out": "signed_out", keychain: "keychain", unexpected: "unexpected",
};

const DAY_SECONDS = 24 * 60 * 60;

/** Your own work in that time. */
export function workStats(state: DemoState, accountId: number | null, span: WorkSpan): WorkStats {
  if (NO_WORK_SCENARIOS.has(state.scenario)) return emptyWorkStats(span);
  const accounts = accountId === null ? state.accounts : state.accounts.filter((account) => account.id === accountId);
  if (accounts.length === 0) return emptyWorkStats(span);
  const own: PastOwn[] = [];
  const reviewed: PastReview[] = [];
  for (const account of accounts) {
    const generated = generatedWork(account.id, state.now);
    own.push(...generated.own, ...demoRowEntries(state, account.id));
    reviewed.push(...generated.reviewed);
  }
  return countWork(own, reviewed, span);
}

/** What `getHistoryStatus` answers after everything since `since` was loaded. */
export function historyStatuses(state: DemoState, since: number | null): HistoryStatus[] {
  const problem = HISTORY_PROBLEMS[state.scenario];
  return state.accounts.map((account): HistoryStatus => {
    if (NO_WORK_SCENARIOS.has(state.scenario)) {
      return { account_id: account.id, known_since: 0, refreshed_at: state.now, progress: null, problem: null };
    }
    if (state.scenario === "first-sync") {
      return { account_id: account.id, known_since: state.now - 12 * DAY_SECONDS, refreshed_at: null, progress: { done: 120, total: 525 }, problem: null };
    }
    if (problem !== undefined) {
      return { account_id: account.id, known_since: null, refreshed_at: null, progress: null, problem };
    }
    return { account_id: account.id, known_since: since, refreshed_at: since === null ? null : state.now, progress: null, problem: null };
  });
}
