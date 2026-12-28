/** Parse Keep-a-Changelog markdown and slice versions for "What's new". */

import changelogRaw from "../../CHANGELOG.md?raw";
import {
  parseChangelog,
  sectionsSince,
  UNRELEASED_VERSION,
  type ChangelogEntry,
} from "./changelogSections";
import { renderMarkdown } from "./markdown";

export { parseChangelog, sectionsSince, UNRELEASED_VERSION } from "./changelogSections";
export type { ChangelogEntry, ParseChangelogOptions } from "./changelogSections";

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
