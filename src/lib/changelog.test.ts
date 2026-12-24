import { describe, expect, it } from "vitest";

import {
  BUNDLED_CHANGELOG_RAW,
  changelogHtml,
  changelogMarkdown,
  entriesSinceCurrent,
  fullChangelogEntries,
  parseChangelog,
  sectionsSince,
  UNRELEASED_VERSION,
} from "./changelog";
import { renderMarkdown } from "./markdown";

const RAW = `# Changelog

## [Unreleased]

### Added

- Something new.

## [2.1.0] - 2026-12-24

### Fixed

- A bug (#12).

## [2.0.0] - 2026-12-01

### Added

- First release.
`;

describe("changelog parsing", () => {
  it("parses released versions and drops unreleased changes by default", () => {
    const entries = parseChangelog(RAW);
    expect(entries.map((entry) => entry.version)).toEqual(["2.1.0", "2.0.0"]);
    expect(entries[0]).toMatchObject({ date: "2026-12-24" });
    expect(entries[0]?.body).toContain("[#12]");
  });

  it("keeps unreleased changes when asked", () => {
    const entries = parseChangelog(RAW, { includeUnreleased: true });
    expect(entries[0]?.version).toBe(UNRELEASED_VERSION);
    expect(entries[0]?.date).toBe("");
    expect(entries[0]?.body).toContain("Something new.");
  });

  it("slices everything newer than the last seen version up to the current one", () => {
    const entries = parseChangelog(RAW);
    expect(sectionsSince(entries, "2.0.0", "2.1.0").map((entry) => entry.version)).toEqual([
      "2.1.0",
    ]);
    expect(sectionsSince(entries, null, "2.1.0")).toEqual([]);
    expect(sectionsSince(entries, "2.1.0", "2.1.0")).toEqual([]);
    expect(sectionsSince(entries, "1.9.0", "2.1.0").map((entry) => entry.version)).toEqual([
      "2.1.0",
      "2.0.0",
    ]);
  });

  it("bundles the repository changelog and renders markdown", () => {
    expect(BUNDLED_CHANGELOG_RAW).toContain("## [Unreleased]");
    const chunks = fullChangelogEntries();
    expect(chunks.length).toBeGreaterThan(0);
    expect(chunks[0]?.version).toBe(UNRELEASED_VERSION);
    const markdown = changelogMarkdown(chunks);
    expect(markdown).toContain("## Unreleased");
    const html = changelogHtml(chunks);
    expect(html).toContain("<h2");
    expect(renderMarkdown("**strong**")).toContain("<strong>strong</strong>");
    expect(renderMarkdown("")).toBe("");
    expect(entriesSinceCurrent(null, "2.0.0")).toEqual([]);
  });
});
