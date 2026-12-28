import { describe, expect, it } from "vitest";

import {
  changelogHtml,
  changelogMarkdown,
  entriesSinceCurrent,
  fullChangelogEntries,
  parseChangelog,
  sectionsSince,
  UNRELEASED_VERSION,
  whatsNewHtml,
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

  it.each([
    ["the next alpha", "2.2.0-alpha.1", "2.2.0-alpha.2", ["2.2.0-alpha.2"]],
    ["the first alpha", "2.1.0", "2.2.0-alpha.1", ["2.2.0-alpha.1"]],
    ["the release after its alphas", "2.1.0-alpha.2", "2.1.0", ["2.1.0"]],
    ["an alpha that is older than what was there", "2.1.0", "2.1.0-alpha.1", []],
  ])("knows what is new in %s", (_name, lastSeen, current, versions) => {
    const entries = parseChangelog(RAW, { includeUnreleased: true });
    expect(sectionsSince(entries, lastSeen, current).map((entry) => entry.version)).toEqual(
      versions,
    );
  });

  it("gives every version its heading, and unreleased changes too", () => {
    const markdown = changelogMarkdown(parseChangelog(RAW, { includeUnreleased: true }));
    expect(markdown).toContain("## Unreleased\n\n### Added");
    expect(markdown).toContain("## v2.1.0 - 2026-12-24\n\n### Fixed");
  });

  it("bundles the repository changelog and renders markdown", () => {
    const chunks = fullChangelogEntries();
    expect(chunks.length).toBeGreaterThan(0);
    const html = changelogHtml(chunks);
    expect(html).toContain("<h2");
    expect(renderMarkdown("**strong**")).toContain("<strong>strong</strong>");
    expect(renderMarkdown("")).toBe("");
    expect(entriesSinceCurrent(null, "2.0.0")).toEqual([]);
  });

  it("names the versions only when there is more than one", () => {
    const newer = { version: "2.1.0", date: "2026-12-24", body: "- Newer." };
    const older = { version: "2.0.0", date: "2026-12-01", body: "- Older." };
    expect(whatsNewHtml([newer])).toContain("Newer.");
    expect(whatsNewHtml([newer])).not.toContain("2.1.0");
    const both = whatsNewHtml([newer, older]);
    expect(both).toContain("v2.1.0");
    expect(both).toContain("v2.0.0");
  });

  it("finds what is new in 2.0.0 in the bundled file, released or not", () => {
    const entries = entriesSinceCurrent("1.9.0", "2.0.0");
    expect(entries.map((entry) => entry.version)).toEqual(["2.0.0"]);
    expect(entries[0]?.body).toContain("The inbox.");
  });

  it("takes Unreleased for the running version while that has no section of its own", () => {
    const raw = `## [Unreleased]

### Added

- New work.

## [1.9.0] - 2026-11-01

### Added

- Older work.
`;
    const since = sectionsSince(
      parseChangelog(raw, { includeUnreleased: true }),
      "1.9.0",
      "2.0.0",
    );
    expect(since).toHaveLength(1);
    expect(since[0]?.body).toContain("New work.");
    expect(changelogMarkdown(since)).toContain("## v2.0.0");
    expect(changelogMarkdown(since)).not.toContain("Unreleased");
  });

  it("uses a released 2.0.0 section and leaves Unreleased out once it exists", () => {
    const raw = `## [Unreleased]

### Added

- Later work.

## [2.0.0] - 2026-12-24

### Added

- Shipped work.
`;
    const entries = parseChangelog(raw, { includeUnreleased: true });
    const since = sectionsSince(entries, "1.9.0", "2.0.0");
    expect(since).toHaveLength(1);
    expect(since[0]?.version).toBe("2.0.0");
    expect(since[0]?.date).toBe("2026-12-24");
    expect(since[0]?.body).toContain("Shipped work.");
    expect(since[0]?.body).not.toContain("Later work.");
  });
});
