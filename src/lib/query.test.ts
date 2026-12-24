import { describe, expect, it } from "vitest";

import type { Row } from "@/api/types";
import {
  addToken,
  hasToken,
  isSort,
  parseQuery,
  removeToken,
  toggleToken,
} from "./query";
import { makeTestPerson, makeTestRow } from "./testFixtures";

const NOW = 1_000_000;
const DAY = 86_400;

function row(overrides: Partial<Row> = {}): Row {
  return makeTestRow({
    title: "Fix the cache",
    owner: "acme",
    repo: "web",
    number: 42,
    author: makeTestPerson("ada"),
    head_branch: "feature/cache",
    updated_at: NOW - DAY,
    ...overrides,
  });
}

const matches = (text: string, item: Row, now = NOW): boolean =>
  parseQuery(text, now)(item);

describe("plain words", () => {
  const item = row();

  it("matches title, repository, author, branch and number", () => {
    expect(matches("cache", item)).toBe(true);
    expect(matches("acme/web", item)).toBe(true);
    expect(matches("web", item)).toBe(true);
    expect(matches("ada", item)).toBe(true);
    expect(matches("feature/cache", item)).toBe(true);
    expect(matches("#42", item)).toBe(true);
    expect(matches("nope", item)).toBe(false);
  });

  it("requires every plain word to appear somewhere", () => {
    expect(matches("fix acme ada", item)).toBe(true);
    expect(matches("fix missing", item)).toBe(false);
  });

  it("ignores case and accents", () => {
    const accented = row({ title: "Caf\u00e9 r\u00e9sum\u00e9", author: makeTestPerson("\u00c9mile") });
    expect(matches("CAFE RESUME", accented)).toBe(true);
    expect(matches("emile", accented)).toBe(true);
  });

  it("matches quoted phrases with spaces", () => {
    const item2 = row({ title: "Fix the big thing" });
    expect(matches('"big thing"', item2)).toBe(true);
    expect(matches('"thing big"', item2)).toBe(false);
  });

  it("matches an empty query", () => {
    expect(matches("", item)).toBe(true);
    expect(matches("   ", item)).toBe(true);
  });

  it("matches titles with code without the backticks on either side", () => {
    const coded = row({ title: "Fix `parseConfig` for empty files" });
    expect(matches("parseConfig for", coded)).toBe(true);
    expect(matches("`parseConfig`", coded)).toBe(true);
    expect(matches("parseConfig`", coded)).toBe(true);
    expect(matches('"parseConfig for"', coded)).toBe(true);
  });
});

describe("search tokens", () => {
  it("filters by author", () => {
    expect(matches("author:ada", row())).toBe(true);
    expect(matches("author:ben", row())).toBe(false);
    expect(matches("-author:ada", row())).toBe(false);
    const spaced = row({ author: makeTestPerson("ben okafor") });
    expect(matches('author:"ben okafor"', spaced)).toBe(true);
  });

  it("filters by repo name or owner/name", () => {
    expect(matches("repo:web", row())).toBe(true);
    expect(matches("repo:acme/web", row())).toBe(true);
    expect(matches("repo:api", row())).toBe(false);
    expect(matches("repo:acme/api", row())).toBe(false);
    expect(matches("-repo:web", row())).toBe(false);
  });

  it("filters by label", () => {
    const labelled = row({ labels: [{ name: "performance", color: "a371f7" }] });
    expect(matches("label:performance", labelled)).toBe(true);
    expect(matches("label:PERFORMANCE", labelled)).toBe(true);
    expect(matches("label:bug", labelled)).toBe(false);
    expect(matches("-label:performance", labelled)).toBe(false);
  });

  it("filters by reviewer", () => {
    const item = row({
      reviewers: [
        {
          reviewer: { kind: "team", name: "acme/platform", avatar_url: null },
          is_you: false,
          progress: "pending",
          at: NOW,
        },
      ],
    });
    expect(matches("reviewer:acme/platform", item)).toBe(true);
    expect(matches("reviewer:emeka", item)).toBe(false);
    expect(matches("-reviewer:acme/platform", item)).toBe(false);
  });

  it("handles every is: value", () => {
    expect(matches("is:new", row({ is_new: true }))).toBe(true);
    expect(matches("is:draft", row({ status: "draft" }))).toBe(true);
    expect(matches("is:approved", row({ status: "approved" }))).toBe(true);
    expect(matches("is:changes", row({ status: "changes_requested" }))).toBe(true);
    expect(matches("is:queued", row({ status: "queued" }))).toBe(true);
    expect(
      matches(
        "is:queued",
        row({
          queue: { position: 1, entered_at: NOW, estimated_seconds: null },
        }),
      ),
    ).toBe(true);
    expect(
      matches(
        "is:failing",
        row({ checks: { state: "failed", total: 2, passed: 1, failed: 1, running: 0 } }),
      ),
    ).toBe(true);
    expect(
      matches(
        "is:running",
        row({ checks: { state: "running", total: 2, passed: 1, failed: 0, running: 1 } }),
      ),
    ).toBe(true);
    expect(matches("is:conflicts", row({ has_conflicts: true }))).toBe(true);
    expect(
      matches("is:unresolved", row({ threads: { needs_you: 0, open: 1, resolved: 0 } })),
    ).toBe(true);
    expect(matches("is:unassigned", row({ reviewers: [] }))).toBe(true);
    expect(matches("is:unassigned", row())).toBe(false);
    expect(matches("is:stale", row({ updated_at: NOW - 7 * DAY }))).toBe(true);
    expect(matches("is:stale", row({ updated_at: NOW - 6 * DAY }))).toBe(false);
    expect(matches("-is:stale", row())).toBe(true);
  });

  it.each([
    "is:",
    "is:f",
    "IS:FAIL",
    "-is:",
    "author:",
    "repo:",
    'label:"',
    'label:" ',
    "web is:dra",
  ])("filters nothing with %s, which is still being typed", (text) => {
    expect(matches(text, row())).toBe(true);
  });

  describe("names", () => {
    const item = row({
      labels: [{ name: "needs design", color: "a371f7" }],
      reviewers: [
        {
          reviewer: { kind: "team", name: "acme/platform", avatar_url: null },
          is_you: false,
          progress: "pending",
          at: NOW,
        },
      ],
    });

    it.each([
      "author:ada",
      "repo:web",
      "repo:acme/web",
      'repo:"acme/web"',
      'label:"needs design"',
      "reviewer:acme/platform",
    ])("keeps what %s finds while it's being typed", (text) => {
      const start = text.indexOf(":") + 1;
      const typed = Array.from({ length: text.length - start + 1 }, (_, count) =>
        text.slice(0, start + count),
      );
      expect(typed.filter((part) => !matches(part, item))).toEqual([]);
    });

    it.each([
      ['author:"ada"', true],
      ['author:"ad"', false],
      ['repo:"web"', true],
      ['repo:"acme/web"', true],
      ['repo:"acme"', false],
      ['label:"NEEDS DESIGN"', true],
      ['label:"design"', false],
      ['-label:"design"', true],
      ['reviewer:"acme/platform"', true],
      ['reviewer:"platform"', false],
    ])("wants the whole name in quotes: %s", (text, expected) => {
      expect(matches(text, item)).toBe(expected);
    });
  });

  it("treats unknown tokens as ordinary words", () => {
    const item = row({ title: "Fix foo:bar and is:banana" });
    expect(matches("foo:bar", item)).toBe(true);
    expect(matches("is:banana", item)).toBe(true);
    expect(matches("unknown:thing", row())).toBe(false);
  });

  it("negates plain words too", () => {
    expect(matches("-cache", row())).toBe(false);
    expect(matches("-other", row())).toBe(true);
  });
});

describe("chips helpers", () => {
  it("adds and removes tokens without touching quoted text", () => {
    expect(addToken("repo:web", "is:failing")).toBe("repo:web is:failing");
    expect(addToken("", "is:failing")).toBe("is:failing");
    expect(addToken("is:failing", "is:failing")).toBe("is:failing");
    expect(removeToken("repo:web is:failing", "is:failing")).toBe("repo:web");
    expect(removeToken("is:failing", "is:failing")).toBe("");
    expect(removeToken('author:"ben okafor" is:draft', "is:draft")).toBe(
      'author:"ben okafor"',
    );
  });

  it("toggles a token", () => {
    expect(toggleToken("repo:web", "is:stale")).toBe("repo:web is:stale");
    expect(toggleToken("repo:web is:stale", "is:stale")).toBe("repo:web");
  });

  it("detects tokens case insensitively and leaves negated ones alone", () => {
    expect(hasToken("repo:web IS:FAILING", "is:failing")).toBe(true);
    expect(hasToken("-is:failing", "is:failing")).toBe(false);
    expect(toggleToken("-is:failing", "is:failing")).toBe("-is:failing is:failing");
  });

  it("recognises the sort values", () => {
    expect(isSort("updated")).toBe(true);
    expect(isSort("longest")).toBe(true);
    expect(isSort("other")).toBe(false);
  });
});
