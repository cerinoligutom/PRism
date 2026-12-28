// What the components of the docs show, all of it from the app. The search
// index needs the same words, and VitePress reads its configuration before the
// alias "@" exists, so the imports here are relative. The build lists them as
// "without a file extension", which matters only to a way of loading the
// configuration that Vite doesn't use yet.

import type { CheckState, Row, Section } from "../../../../src/api/types";
import {
  GUIDE_ASK_BOXES,
  GUIDE_CHECKS,
  GUIDE_CHECK_ORDER,
  GUIDE_CHECK_SKIPPED,
  GUIDE_PARTS,
  GUIDE_PART_ORDER,
  GUIDE_REVIEWERS,
  GUIDE_REVIEWER_EXTRAS,
  GUIDE_REVIEWER_ORDER,
  GUIDE_STANDINGS,
  GUIDE_STANDING_ORDER,
  GUIDE_STATES,
  GUIDE_STATE_ORDER,
  GUIDE_THREADS,
  GUIDE_THREAD_ORDER,
  GUIDE_TONES,
  GUIDE_TONE_ORDER,
  GUIDE_WORK_STATS,
  guideAskEntry,
  guideReviewerEntry,
  type GuidePartId,
} from "../../../../src/lib/guide";
import { sampleChecks, sampleRow, sampleStandingRow, sampleStats } from "../../../../src/lib/guideSample";
import { keyLabel } from "../../../../src/lib/platform";
import { pullRequestStats, type PaneStat } from "../../../../src/lib/pullRequestStats";
import { NEEDS_YOU_SECTIONS, SECTION_INFO, SECTION_ORDER } from "../../../../src/lib/sections";
import { standing, type Standing, type StandingKind, type StateKind } from "../../../../src/lib/signals";
import { KEYBOARD_SHORTCUTS } from "../../../../src/lib/shortcuts";
import type { Tone } from "../../../../src/lib/tones";
import { WORK_STAT_IDS, WORK_STATS, type WorkStatId } from "../../../../src/lib/workStats";

/** One moment for every sample time, so the built page and the browser agree. */
export const DOCS_NOW = Date.UTC(2026, 0, 1) / 1000;

export const GUIDE_FIGURE_ALT =
  "A pull request as PRism's lists show it, with the numbers 1 to 9 on its parts";

export interface RowPartText {
  readonly id: GuidePartId;
  readonly number: number;
  readonly name: string;
  readonly text: string;
}

export function rowParts(): readonly RowPartText[] {
  return GUIDE_PART_ORDER.map((id, index) => ({
    id,
    number: index + 1,
    name: GUIDE_PARTS[id].name,
    text: GUIDE_PARTS[id].text,
  }));
}

export type AskBoxId = "reply" | "review" | "way" | "good";

export interface AskSignRow {
  readonly kind: (typeof GUIDE_ASK_BOXES)[number]["kinds"][number];
  readonly short: string;
  readonly text: string;
}

export function askSigns(id: AskBoxId): { readonly rows: readonly AskSignRow[]; readonly foot: string } {
  const box = GUIDE_ASK_BOXES.find((candidate) => candidate.id === id);
  if (box === undefined) throw new Error(`Unknown ask box: ${id}`);
  return {
    rows: box.kinds.map((kind) => {
      const entry = guideAskEntry(kind);
      return { kind, short: entry.short, text: entry.text };
    }),
    foot: box.foot,
  };
}

export interface StateSignRow {
  readonly kind: StateKind;
  readonly short: string;
  readonly text: string;
}

export function stateSigns(): readonly StateSignRow[] {
  return GUIDE_STATE_ORDER.map((kind) => ({
    kind,
    short: GUIDE_STATES[kind].short,
    text: GUIDE_STATES[kind].text,
  }));
}

export interface StandingSignRow {
  readonly kind: StandingKind;
  readonly standing: Standing;
  readonly text: string;
}

export function standingSigns(): readonly StandingSignRow[] {
  return GUIDE_STANDING_ORDER.map((kind) => ({
    kind,
    standing: standing(sampleStandingRow(kind, DOCS_NOW), DOCS_NOW),
    text: GUIDE_STANDINGS[kind],
  }));
}

export type ThreadSignKind = (typeof GUIDE_THREAD_ORDER)[number];

export interface ThreadSignRow {
  readonly kind: ThreadSignKind;
  readonly short: string;
  readonly text: string;
}

/** The app's sentence starts with the label. In the docs the label stands beside it. */
function withoutLabel(short: string, text: string): string {
  const label = `**${short}**: `;
  if (!text.startsWith(label)) return text;
  const rest = text.slice(label.length);
  return rest.charAt(0).toUpperCase() + rest.slice(1);
}

export function threadSigns(): readonly ThreadSignRow[] {
  return GUIDE_THREAD_ORDER.map((kind) => {
    const { short, text } = GUIDE_THREADS[kind];
    return { kind, short, text: withoutLabel(short, text) };
  });
}

export interface ReviewerSignRow {
  readonly kind: (typeof GUIDE_REVIEWER_ORDER)[number];
  readonly short: string;
  readonly text: string;
}

/** The reviewers that explain themselves, without the aliases of `like`. */
export function reviewerSigns(): readonly ReviewerSignRow[] {
  const kinds = GUIDE_REVIEWER_ORDER.filter((kind) => !("like" in GUIDE_REVIEWERS[kind]));
  return kinds.map((kind) => {
    const entry = guideReviewerEntry(kind);
    return { kind, short: entry.short, text: entry.text };
  });
}

export type ReviewerExtraId = "ring" | "team";

export interface ReviewerExtraSign {
  readonly id: ReviewerExtraId;
  readonly short: string;
  readonly text: string;
}

export function reviewerExtraSigns(): readonly ReviewerExtraSign[] {
  return [
    { id: "ring", short: GUIDE_REVIEWER_EXTRAS.ring.short, text: GUIDE_REVIEWER_EXTRAS.ring.text },
    { id: "team", short: GUIDE_REVIEWER_EXTRAS.team.short, text: GUIDE_REVIEWER_EXTRAS.team.text },
  ];
}

export interface CheckSignRow {
  readonly state: CheckState | "skipped";
  readonly short: string;
  readonly text: string;
  readonly done: number;
  readonly total: number;
}

export function checkSigns(): readonly CheckSignRow[] {
  const rows: CheckSignRow[] = GUIDE_CHECK_ORDER.map((state) => {
    const checks = sampleChecks(state);
    return {
      state,
      short: GUIDE_CHECKS[state].short,
      text: GUIDE_CHECKS[state].text,
      done: checks.passed + checks.failed,
      total: checks.total,
    };
  });
  rows.push({
    state: "skipped",
    short: GUIDE_CHECK_SKIPPED.short,
    text: GUIDE_CHECK_SKIPPED.text,
    done: 0,
    total: 0,
  });
  return rows;
}

export interface ColourSignRow {
  readonly tone: Tone;
  readonly name: string;
  readonly text: string;
}

export function colourSigns(): readonly ColourSignRow[] {
  return GUIDE_TONE_ORDER.map((tone) => ({
    tone,
    name: GUIDE_TONES[tone].name,
    text: GUIDE_TONES[tone].text,
  }));
}

export type SectionSignGroup = "you" | "others";

export interface SectionSignRow {
  readonly section: Section;
  readonly name: string;
  readonly explanation: string;
}

export function sectionSigns(group: SectionSignGroup): readonly SectionSignRow[] {
  const wantsNeedsYou = group === "you";
  return SECTION_ORDER.filter((section) => NEEDS_YOU_SECTIONS.has(section) === wantsNeedsYou).map(
    (section) => ({
      section,
      name: SECTION_INFO[section].name,
      explanation: SECTION_INFO[section].explanation,
    }),
  );
}

export interface PaneStatsData {
  readonly state: Row["state"];
  readonly stats: readonly PaneStat[];
}

export function paneStatsData(): PaneStatsData {
  const row = sampleRow(DOCS_NOW);
  const groups = pullRequestStats(row, sampleStats(DOCS_NOW), DOCS_NOW);
  return { state: row.state, stats: [...groups.times, ...groups.counts] };
}

export interface WorkStatSignRow {
  readonly id: WorkStatId;
  readonly label: string;
  readonly text: string;
  readonly tone: Tone;
}

export function workStatSigns(): readonly WorkStatSignRow[] {
  return WORK_STAT_IDS.map((id) => ({
    id,
    label: WORK_STATS[id].label,
    text: GUIDE_WORK_STATS[id],
    tone: WORK_STATS[id].tone,
  }));
}

/** The docs spell the Mac key out, where the app's dialog uses the Command symbol. */
export function macKeyName(key: string): string {
  return keyLabel(key, "macos").replace("\u2318", "Cmd+");
}

export function otherKeyName(key: string): string {
  return keyLabel(key, "windows");
}

export interface KeyName {
  readonly mac: string;
  readonly other: string;
  readonly differs: boolean;
}

export function keyNames(key: string): KeyName {
  const mac = macKeyName(key);
  const other = otherKeyName(key);
  return { mac, other, differs: mac !== other };
}

export function keyListLabels(): readonly { readonly keys: readonly KeyName[]; readonly label: string }[] {
  return KEYBOARD_SHORTCUTS.map((shortcut) => ({
    keys: shortcut.keys.map(keyNames),
    label: shortcut.label,
  }));
}
