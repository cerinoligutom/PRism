import type { Row, Section, SectionSetting } from "@/api/types";
import type { Tone } from "./tones";

export interface SectionInfo {
  readonly name: string;
  readonly explanation: string;
  /** Of its icon, see `SectionIcon.vue`. */
  readonly tone: Tone;
}

export const SECTION_INFO: Record<Section, SectionInfo> = {
  needs_reply: {
    name: "Needs your reply",
    explanation: "Someone is waiting for your answer in a conversation.",
    tone: "talk",
  },
  needs_review: {
    name: "Needs your review",
    explanation: "You were asked to review, or you haven't submitted your review.",
    tone: "review",
  },
  needs_action: {
    name: "Needs action",
    explanation: "Yours, with changes requested, failed checks, conflicts, or a branch rule in the way.",
    tone: "stop",
  },
  ready_to_merge: {
    name: "Ready to merge",
    explanation: "Yours, and nothing is left but to merge it.",
    tone: "go",
  },
  team_review: {
    name: "Needs your teams' review",
    explanation: "One of your teams was asked to review.",
    tone: "review",
  },
  waiting: {
    name: "Waiting for review or checks",
    explanation: "Yours, and it's someone else's turn.",
    tone: "quiet",
  },
  drafts: {
    name: "Your drafts",
    explanation: "Yours, and not ready for review.",
    tone: "quiet",
  },
  merging: {
    name: "Merging",
    explanation: "Yours, and in the merge queue.",
    tone: "moving",
  },
};

/** Section::ALL in the Rust model: the default order. */
export const SECTION_ORDER: readonly Section[] = [
  "needs_reply",
  "needs_review",
  "needs_action",
  "ready_to_merge",
  "team_review",
  "waiting",
  "drafts",
  "merging",
];

export const NEEDS_YOU_SECTIONS: ReadonlySet<Section> = new Set([
  "needs_reply",
  "needs_review",
  "needs_action",
  "ready_to_merge",
  "team_review",
]);

export const WAITING_SECTIONS: ReadonlySet<Section> = new Set(["waiting", "merging"]);

export function sectionName(section: Section): string {
  return SECTION_INFO[section].name;
}

/** When the latest thing it asks of you came up. The row shows that time, `updated_at` it doesn't. */
function lastAskedAt(row: Row): number {
  return row.asks.length === 0 ? row.updated_at : Math.max(...row.asks.map((ask) => ask.at));
}

/**
 * The one that asked last comes first. Those that asked at the same moment,
 * such as a stack, are in the order of their numbers, so a push can't swap them.
 */
function compareAsked(a: Row, b: Row): number {
  return lastAskedAt(b) - lastAskedAt(a) || a.number - b.number;
}

export interface SectionGroup {
  readonly section: Section;
  readonly name: string;
  readonly explanation: string;
  readonly rows: readonly Row[];
}

/**
 * Rows grouped into the visible sections, in the order the settings give. Each
 * section starts with what was asked of you last.
 * Empty visible sections are kept so the page can name them at the end.
 */
export function groupSections(
  rows: readonly Row[],
  sections: readonly SectionSetting[],
): SectionGroup[] {
  const bySection = new Map<Section, Row[]>();
  for (const row of rows) {
    if (row.section === null) continue;
    const bucket = bySection.get(row.section);
    if (bucket === undefined) bySection.set(row.section, [row]);
    else bucket.push(row);
  }
  const groups: SectionGroup[] = [];
  for (const setting of sections) {
    if (!setting.visible) continue;
    if (groups.some((group) => group.section === setting.section)) continue;
    const info = SECTION_INFO[setting.section];
    groups.push({
      section: setting.section,
      name: info.name,
      explanation: info.explanation,
      rows: (bySection.get(setting.section) ?? []).sort(compareAsked),
    });
  }
  return groups;
}

export interface InboxSummary {
  readonly needYou: number;
  readonly waitForOthers: number;
  readonly text: string;
}

export function summariseInbox(rows: readonly Row[]): InboxSummary {
  let needYou = 0;
  let waitForOthers = 0;
  for (const row of rows) {
    if (row.section === null) continue;
    if (NEEDS_YOU_SECTIONS.has(row.section)) needYou += 1;
    else if (WAITING_SECTIONS.has(row.section)) waitForOthers += 1;
  }
  const needVerb = needYou === 1 ? "needs" : "need";
  const waitVerb = waitForOthers === 1 ? "waits" : "wait";
  const parts: string[] = [];
  if (needYou > 0) parts.push(`${needYou} ${needVerb} you`);
  if (waitForOthers > 0) parts.push(`${waitForOthers} ${waitVerb} for others`);
  return { needYou, waitForOthers, text: parts.join(", ") };
}

export interface SplitRows {
  readonly recent: readonly Row[];
  readonly older: readonly Row[];
}

/** Split rows into the recent ones and those without an update for recent_days. */
export function splitOlderRows(
  rows: readonly Row[],
  recentDays: number,
  now: number,
): SplitRows {
  if (recentDays <= 0) return { recent: rows, older: [] };
  const cutoff = recentDays * 24 * 60 * 60;
  const recent: Row[] = [];
  const older: Row[] = [];
  for (const row of rows) {
    if (!row.is_new && now - row.updated_at >= cutoff) older.push(row);
    else recent.push(row);
  }
  return { recent, older };
}

/** One line naming the sections that are visible but have no pull requests. */
export function emptySectionsText(sections: readonly Section[]): string {
  const names = sections.map((section) => sectionName(section));
  if (names.length === 0) return "";
  if (names.length === 1) return `Empty: ${names[0]}`;
  if (names.length === 2) return `Empty: ${names[0]} and ${names[1]}`;
  return `Empty: ${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;
}
