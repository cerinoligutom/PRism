import type { HistoryStatus, WorkNumbers, WorkSpan, WorkStats } from "../types";
import type { DemoState } from "./scenarios";

const NO_WORK: WorkNumbers = {
  opened: 0,
  merged: 0,
  closed: 0,
  additions: 0,
  deletions: 0,
  merged_after_review: 0,
  merged_first_try: 0,
  merge_seconds: null,
  first_review_seconds: null,
  reviewed: 0,
  approved: 0,
  changes_requested: 0,
  commented: 0,
  code_comments: 0,
  answer_seconds: null,
};

/** Your own work in that time. */
export function workStats(
  _state: DemoState,
  _accountId: number | null,
  span: WorkSpan,
): WorkStats {
  return {
    now: NO_WORK,
    before: NO_WORK,
    parts: span.edges.slice(0, -1).map((from) => ({ from, merged: 0, reviewed: 0 })),
    repositories: [],
    people: [],
    merged: [],
    reviewed: [],
  };
}

/** What `getHistoryStatus` answers after everything since `since` was loaded. */
export function historyStatuses(state: DemoState, since: number | null): HistoryStatus[] {
  return state.accounts.map((account) => ({
    account_id: account.id,
    known_since: since,
    refreshed_at: since === null ? null : state.now,
    progress: null,
    problem: null,
  }));
}
