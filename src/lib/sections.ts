import type { Row, Section, SectionSetting } from "@/api/types";

export interface SectionInfo {
  readonly name: string;
  readonly explanation: string;
}

export const SECTION_INFO: Record<Section, SectionInfo> = {
  needs_reply: {
    name: "Needs your reply",
    explanation: "Someone is waiting for your answer in a conversation.",
  },
  needs_review: {
    name: "Needs your review",
    explanation: "You were asked to review, or you haven't submitted your review.",
  },
  needs_action: {
    name: "Needs action",
    explanation: "Yours, with changes requested, failed checks, conflicts, or a branch rule in the way.",
  },
  ready_to_merge: {
    name: "Ready to merge",
    explanation: "Yours, and nothing is left but to merge it.",
  },
  team_review: {
    name: "Needs your teams' review",
    explanation: "One of your teams was asked to review.",
  },
  waiting: {
    name: "Waiting for review or checks",
    explanation: "Yours, and it's someone else's turn.",
  },
  drafts: {
    name: "Your drafts",
    explanation: "Yours, and not ready for review.",
  },
  merging: {
    name: "Merging",
    explanation: "Yours, and in the merge queue.",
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

export function sectionExplanation(section: Section): string {
  return SECTION_INFO[section].explanation;
}

export interface SectionGroup {
  readonly section: Section;
  readonly name: string;
  readonly explanation: string;
  readonly rows: readonly Row[];
}

/**
 * Rows grouped into the visible sections, in the order the settings give.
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
      rows: bySection.get(setting.section) ?? [],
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
  return {
    needYou,
    waitForOthers,
    text: `${needYou} ${needVerb} you, ${waitForOthers} ${waitVerb} for others`,
  };
}
