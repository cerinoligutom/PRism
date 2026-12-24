import type { Group, ListName, Row, Sort } from "@/api/types";
import { parseQuery } from "./query";

export const LIST_NAMES: Record<ListName, string> = {
  authored: "Authored by me",
  review_requested: "Review requests",
  assigned: "Assigned to me",
  involved: "Involves me",
  tracked: "Tracked",
  all: "All pull requests",
};

/** The lists shown in the sidebar, in their usual order. */
export const SIDEBAR_LISTS = [
  "authored",
  "review_requested",
  "assigned",
  "involved",
  "tracked",
] as const satisfies readonly ListName[];

export const SORT_LABELS: Record<Sort, string> = {
  updated: "Recently updated",
  newest: "Newest",
  oldest: "Oldest",
  longest: "Longest in status",
};

export const GROUP_LABELS: Record<Group, string> = {
  none: "No grouping",
  repository: "Repository",
};

export interface ListState {
  readonly query: string;
  readonly sort: Sort;
  readonly group: Group;
}

/** The search, sort and grouping a list has when it's untouched. */
export const DEFAULT_LIST_STATE: ListState = {
  query: "",
  sort: "updated",
  group: "none",
};

/** Whether the search, sort or grouping has changed from what a view or list has. */
export function listStateDiffers(a: ListState, b: ListState): boolean {
  return (
    a.query.trim() !== b.query.trim() ||
    a.sort !== b.sort ||
    a.group !== b.group
  );
}

export function listName(list: ListName): string {
  return LIST_NAMES[list];
}

export function asListName(value: unknown): ListName | null {
  switch (value) {
    case "authored":
    case "review_requested":
    case "assigned":
    case "involved":
    case "tracked":
    case "all":
      return value;
    default:
      return null;
  }
}

export function inList(row: Row, list: ListName): boolean {
  switch (list) {
    case "authored":
      return row.lists.authored;
    case "review_requested":
      return row.lists.review_requested;
    case "assigned":
      return row.lists.assigned;
    case "involved":
      return row.lists.involved;
    case "tracked":
      return row.lists.tracked;
    case "all":
      return true;
    default:
      return false;
  }
}

export interface ListFilter {
  readonly list: ListName;
  readonly query?: string;
  readonly now?: number;
}

export function filterRows(rows: readonly Row[], filter: ListFilter): Row[] {
  const matches = parseQuery(filter.query ?? "", filter.now);
  return rows.filter((row) => inList(row, filter.list) && matches(row));
}

function compareStable(a: Row, b: Row): number {
  const account = a.key.account_id - b.key.account_id;
  if (account !== 0) return account;
  if (a.key.id < b.key.id) return -1;
  if (a.key.id > b.key.id) return 1;
  return 0;
}

function compareNumericDesc(a: number, b: number): number {
  return b - a;
}

function compareNumericAsc(a: number, b: number): number {
  return a - b;
}

export function sortRows(rows: readonly Row[], sort: Sort): Row[] {
  const copy = rows.slice();
  switch (sort) {
    case "updated":
      copy.sort(
        (a, b) =>
          compareNumericDesc(a.updated_at, b.updated_at) || compareStable(a, b),
      );
      break;
    case "newest":
      copy.sort(
        (a, b) => compareNumericDesc(a.opened_at, b.opened_at) || compareStable(a, b),
      );
      break;
    case "oldest":
      copy.sort(
        (a, b) => compareNumericAsc(a.opened_at, b.opened_at) || compareStable(a, b),
      );
      break;
    case "longest":
      copy.sort(
        (a, b) => compareNumericAsc(a.status_since, b.status_since) || compareStable(a, b),
      );
      break;
    default:
      break;
  }
  return copy;
}

export interface RowGroup {
  readonly key: string | null;
  readonly label: string | null;
  readonly rows: readonly Row[];
}

export function groupRows(rows: readonly Row[], group: Group): RowGroup[] {
  if (group === "none") {
    return [{ key: null, label: null, rows: rows.slice() }];
  }
  const buckets = new Map<string, Row[]>();
  for (const row of rows) {
    const label = `${row.owner}/${row.repo}`;
    const bucket = buckets.get(label);
    if (bucket === undefined) buckets.set(label, [row]);
    else bucket.push(row);
  }
  return Array.from(buckets.entries())
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([label, groupRows]) => ({ key: label, label, rows: groupRows }));
}
