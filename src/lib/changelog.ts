/** Parse Keep-a-Changelog markdown and slice versions for "What's new". */

import changelogRaw from "../../CHANGELOG.md?raw";
import { renderMarkdown } from "./markdown";

export const UNRELEASED_VERSION = "Unreleased";
export const BUNDLED_CHANGELOG_RAW = changelogRaw;

export interface ChangelogEntry {
  readonly version: string;
  /** Empty for the Unreleased entry. */
  readonly date: string;
  /** Markdown between this heading and the next `## ` heading. */
  readonly body: string;
}

export interface ParseChangelogOptions {
  includeUnreleased?: boolean;
}

/** Every version in the bundled changelog, including unreleased changes. */
export function fullChangelogEntries(): ChangelogEntry[] {
  return parseChangelog(changelogRaw, { includeUnreleased: true });
}

export function changelogEntryHeading(entry: ChangelogEntry): string {
  if (entry.version === UNRELEASED_VERSION) return "## Unreleased";
  if (entry.date === "") return `## v${entry.version}`;
  return `## v${entry.version} - ${entry.date}`;
}

export function changelogMarkdown(entries: readonly ChangelogEntry[]): string {
  return entries
    .map((entry) => `${changelogEntryHeading(entry)}\n\n${entry.body}`)
    .join("\n\n");
}

export function changelogHtml(entries: readonly ChangelogEntry[]): string {
  return renderMarkdown(changelogMarkdown(entries));
}

/** For "What's new in 2.1.0": a single version needs no heading of its own. */
export function whatsNewHtml(entries: readonly ChangelogEntry[]): string {
  const [first, ...older] = entries;
  if (first !== undefined && older.length === 0) return renderMarkdown(first.body);
  return changelogHtml(entries);
}

export function entriesSinceCurrent(
  lastSeen: string | null,
  current: string,
): ChangelogEntry[] {
  return sectionsSince(
    parseChangelog(changelogRaw, { includeUnreleased: true }),
    lastSeen,
    current,
  );
}

const VERSION_HEADING = /^## \[(\d+\.\d+\.\d+(?:[-+][^\]]+)?)\] - (.+)$/;
const UNRELEASED_HEADING = /^## \[Unreleased\]/i;

/** Split changelog markdown into entries, newest first. */
export function parseChangelog(
  raw: string,
  options?: ParseChangelogOptions,
): ChangelogEntry[] {
  const lines = raw.split(/\r?\n/);
  const entries: ChangelogEntry[] = [];
  const includeUnreleased = options?.includeUnreleased === true;

  type Cursor = { version: string; date: string; start: number };
  let cursor: Cursor | null = null;

  const flush = (endExclusive: number): void => {
    if (cursor === null) return;
    const bodyLines = lines.slice(cursor.start, endExclusive);
    const body = linkifyIssueRefs(
      stripEmptySubsections(bodyLines.join("\n").trim()),
    );
    // Release stamping can leave an empty Unreleased heading behind.
    if (cursor.version === UNRELEASED_VERSION && body === "") return;
    entries.push({ version: cursor.version, date: cursor.date, body });
  };

  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i] ?? "";

    if (UNRELEASED_HEADING.test(line)) {
      flush(i);
      cursor = includeUnreleased
        ? { version: UNRELEASED_VERSION, date: "", start: i + 1 }
        : null;
      continue;
    }

    const match = line.match(VERSION_HEADING);
    if (match !== null) {
      flush(i);
      cursor = {
        version: match[1] ?? "",
        date: match[2]?.trim() ?? "",
        start: i + 1,
      };
      continue;
    }

    if (line.startsWith("## ") && cursor !== null) {
      flush(i);
      cursor = null;
    }
  }

  flush(lines.length);
  return entries;
}

/**
 * Entries newer than `lastSeen` and at most `current`. With no released
 * section for `current`, Unreleased stands in for it; a released section
 * for `current` wins and Unreleased stays out.
 */
export function sectionsSince(
  entries: readonly ChangelogEntry[],
  lastSeen: string | null,
  current: string,
): ChangelogEntry[] {
  if (lastSeen === null) return [];
  if (compareSemver(lastSeen, current) >= 0) return [];

  const hasCurrent = entries.some(
    (entry) =>
      entry.version !== UNRELEASED_VERSION &&
      compareSemver(entry.version, current) === 0,
  );
  const result: ChangelogEntry[] = [];
  for (const entry of entries) {
    if (entry.version === UNRELEASED_VERSION) {
      if (!hasCurrent) result.push({ ...entry, version: current });
      continue;
    }
    if (
      compareSemver(entry.version, lastSeen) > 0 &&
      compareSemver(entry.version, current) <= 0
    ) {
      result.push(entry);
    }
  }
  return result;
}

const PRISM_REPO_URL = "https://github.com/cerinoligutom/PRism";

/** Link #NNN references; lookbehind leaves existing markdown links intact. */
function linkifyIssueRefs(body: string): string {
  if (body === "") return body;
  return body.replace(
    /(?<=^|[\s(])#(\d+)\b/g,
    (_match, num: string) => `[#${num}](${PRISM_REPO_URL}/issues/${num})`,
  );
}

/** Drop empty `### ` blocks left by the release stamping script. */
function stripEmptySubsections(body: string): string {
  if (body === "") return body;
  const lines = body.split(/\r?\n/);
  const out: string[] = [];
  let pendingHeader: string | null = null;
  let pendingLines: string[] = [];

  const flushPending = (): void => {
    if (pendingHeader === null) return;
    const content = pendingLines.join("\n").trim();
    if (content.length > 0) {
      if (out.length > 0) out.push("");
      out.push(pendingHeader);
      out.push("");
      out.push(content);
    }
    pendingHeader = null;
    pendingLines = [];
  };

  for (const line of lines) {
    if (line.startsWith("### ")) {
      flushPending();
      pendingHeader = line;
      continue;
    }
    if (pendingHeader !== null) {
      pendingLines.push(line);
    } else if (line.trim() !== "") {
      out.push(line);
    }
  }
  flushPending();
  return out.join("\n").trim();
}

/** Compare major.minor.patch; pre-release suffixes are ignored. */
function compareSemver(a: string, b: string): number {
  const pa = parseSegments(a);
  const pb = parseSegments(b);
  for (let i = 0; i < 3; i += 1) {
    const av = pa[i] ?? 0;
    const bv = pb[i] ?? 0;
    if (av !== bv) return av - bv;
  }
  return 0;
}

function parseSegments(version: string): readonly number[] {
  const core = version.split(/[-+]/)[0] ?? version;
  return core.split(".").map((seg) => {
    const n = Number.parseInt(seg, 10);
    return Number.isFinite(n) ? n : 0;
  });
}
