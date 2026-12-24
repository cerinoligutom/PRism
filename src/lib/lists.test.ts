import { describe, expect, it } from "vitest";

import type { ListName, Row } from "@/api/types";
import {
  asListName,
  DEFAULT_LIST_STATE,
  filterRows,
  GROUP_LABELS,
  groupRows,
  inList,
  LIST_NAMES,
  listName,
  listStateDiffers,
  SIDEBAR_LISTS,
  SORT_LABELS,
  sortRows,
  type ListState,
} from "./lists";
import { makeTestRow } from "./testFixtures";

const row = (id: string, overrides: Partial<Row> = {}): Row =>
  makeTestRow({ key: { account_id: 1, id }, ...overrides });

describe("list names and membership", () => {
  it("names every list", () => {
    expect(listName("authored")).toBe("Authored by me");
    expect(listName("review_requested")).toBe("Review requests");
    expect(listName("assigned")).toBe("Assigned to me");
    expect(listName("involved")).toBe("Involves me");
    expect(listName("tracked")).toBe("Tracked");
    expect(listName("all")).toBe("All pull requests");
    expect(SIDEBAR_LISTS).toEqual([
      "authored",
      "review_requested",
      "assigned",
      "involved",
      "tracked",
    ]);
    expect(Object.keys(SORT_LABELS)).toEqual(["updated", "newest", "oldest", "longest"]);
    expect(Object.keys(GROUP_LABELS)).toEqual(["none", "repository"]);
    expect(asListName("authored")).toBe("authored");
    expect(asListName("all")).toBe("all");
    expect(asListName("nope")).toBeNull();
    expect(asListName(null)).toBeNull();
  });

  it("checks each membership flag and includes everything in all", () => {
    const item = row("a", {
      lists: {
        authored: false,
        review_requested: true,
        assigned: false,
        involved: true,
        tracked: false,
      },
    });
    expect(inList(item, "review_requested")).toBe(true);
    expect(inList(item, "involved")).toBe(true);
    expect(inList(item, "authored")).toBe(false);
    expect(inList(item, "assigned")).toBe(false);
    expect(inList(item, "tracked")).toBe(false);
    expect(inList(item, "all")).toBe(true);
    for (const list of Object.keys(LIST_NAMES) as ListName[]) {
      expect(typeof inList(item, list)).toBe("boolean");
    }
  });
});

describe("filterRows", () => {
  const rows = [
    row("a", {
      title: "Fix login",
      lists: {
        authored: true,
        review_requested: false,
        assigned: false,
        involved: true,
        tracked: false,
      },
    }),
    row("b", {
      title: "Add search",
      repo: "api",
      lists: {
        authored: false,
        review_requested: true,
        assigned: false,
        involved: true,
        tracked: false,
      },
    }),
    row("c", {
      title: "Fix logout",
      lists: {
        authored: false,
        review_requested: false,
        assigned: false,
        involved: true,
        tracked: true,
      },
    }),
  ];

  it("filters by list and query together", () => {
    expect(filterRows(rows, { list: "involved" }).map((item) => item.key.id)).toEqual([
      "a",
      "b",
      "c",
    ]);
    expect(filterRows(rows, { list: "involved", query: "fix" }).map((item) => item.key.id)).toEqual([
      "a",
      "c",
    ]);
    expect(filterRows(rows, { list: "tracked", query: "-logout" }).map((item) => item.key.id)).toEqual(
      [],
    );
    expect(filterRows(rows, { list: "review_requested", query: "api" }).map((item) => item.key.id)).toEqual([
      "b",
    ]);
  });
});

describe("sortRows", () => {
  const base = 1_000_000;
  const rows = [
    row("a", { updated_at: base - 10, opened_at: base - 500, status_since: base - 50 }),
    row("b", { updated_at: base - 40, opened_at: base - 100, status_since: base - 10 }),
    row("c", { updated_at: base - 20, opened_at: base - 300, status_since: base - 100 }),
  ];

  it("sorts by the chosen field", () => {
    expect(sortRows(rows, "updated").map((item) => item.key.id)).toEqual(["a", "c", "b"]);
    expect(sortRows(rows, "newest").map((item) => item.key.id)).toEqual(["b", "c", "a"]);
    expect(sortRows(rows, "oldest").map((item) => item.key.id)).toEqual(["a", "c", "b"]);
    expect(sortRows(rows, "longest").map((item) => item.key.id)).toEqual(["c", "a", "b"]);
  });

  it("does not mutate the input", () => {
    const ids = rows.map((item) => item.key.id);
    sortRows(rows, "newest");
    expect(rows.map((item) => item.key.id)).toEqual(ids);
  });
});

describe("groupRows", () => {
  const rows = [
    row("a", { owner: "acme", repo: "web" }),
    row("b", { owner: "acme", repo: "api" }),
    row("c", { owner: "acme", repo: "web" }),
  ];

  it("returns one group when grouping is off", () => {
    const groups = groupRows(rows, "none");
    expect(groups).toHaveLength(1);
    expect(groups[0]?.key).toBeNull();
    expect(groups[0]?.label).toBeNull();
    expect(groups[0]?.rows.map((item) => item.key.id)).toEqual(["a", "b", "c"]);
  });

  it("groups by repository in alphabetical order", () => {
    const groups = groupRows(rows, "repository");
    expect(groups.map((group) => group.label)).toEqual(["acme/api", "acme/web"]);
    expect(groups[1]?.rows.map((item) => item.key.id)).toEqual(["a", "c"]);
  });

});

describe("listStateDiffers", () => {
  const base: ListState = { query: "is:failing", sort: "updated", group: "none" };
  it.each([
    ["no change", { ...base }, false],
    ["the same search with spaces", { ...base, query: "  is:failing  " }, false],
    ["a different search", { ...base, query: "is:draft" }, true],
    ["a different sort", { ...base, sort: "newest" as const }, true],
    ["a different grouping", { ...base, group: "repository" as const }, true],
  ] as const)("reports %s", (_name, next, differs) => {
    expect(listStateDiffers(base, next)).toBe(differs);
  });

  it("treats the defaults as unchanged, including a blank search", () => {
    expect(listStateDiffers(DEFAULT_LIST_STATE, { ...DEFAULT_LIST_STATE })).toBe(false);
    expect(listStateDiffers(DEFAULT_LIST_STATE, { ...DEFAULT_LIST_STATE, query: "   " })).toBe(false);
  });
});
