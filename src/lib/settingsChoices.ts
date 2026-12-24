import type { Section, SectionSetting } from "@/api/types";
import { SECTION_ORDER, sectionName } from "@/lib/sections";

export interface NumberChoice {
  readonly value: number;
  readonly label: string;
}

const RECENT_DAYS: readonly number[] = [7, 14, 30, 60, 90, 0];
const ARCHIVE_DAYS: readonly number[] = [7, 14, 30, 90, 0];
const SYNC_SECONDS: readonly number[] = [30, 60, 120, 300, 900, 1800, 3600, 0];

function daysLabel(days: number): string {
  if (days === 0) return "Never";
  return days === 1 ? "After 1 day" : `After ${days} days`;
}

function syncSecondsLabel(seconds: number): string {
  if (seconds === 0) return "Only when I ask";
  if (seconds === 60) return "Every minute";
  if (seconds === 3600) return "Every hour";
  if (seconds < 60) {
    return seconds === 1 ? "Every second" : `Every ${seconds} seconds`;
  }
  if (seconds % 60 === 0) {
    const minutes = seconds / 60;
    return minutes === 1 ? "Every minute" : `Every ${minutes} minutes`;
  }
  const minutes = Math.floor(seconds / 60);
  const remainder = seconds % 60;
  const minuteText = minutes === 1 ? "minute" : "minutes";
  const secondText = remainder === 1 ? "second" : "seconds";
  return `Every ${minutes} ${minuteText} ${remainder} ${secondText}`;
}

function withCustom(
  presets: readonly number[],
  current: number,
  label: (value: number) => string,
): NumberChoice[] {
  const values = presets.includes(current)
    ? [...presets]
    : [
        ...presets.filter((value) => value !== 0 && value < current),
        current,
        ...presets.filter((value) => value !== 0 && value > current),
        ...(presets.includes(0) ? [0] : []),
      ];
  return values.map((value) => ({ value, label: label(value) }));
}

export function recentDaysChoices(current: number): NumberChoice[] {
  return withCustom(RECENT_DAYS, current, daysLabel);
}

export function archiveDaysChoices(current: number): NumberChoice[] {
  return withCustom(ARCHIVE_DAYS, current, daysLabel);
}

export function syncIntervalChoices(current: number): NumberChoice[] {
  return withCustom(SYNC_SECONDS, current, syncSecondsLabel);
}

export function isDefaultSectionOrder(sections: readonly SectionSetting[]): boolean {
  if (sections.length !== SECTION_ORDER.length) return false;
  return sections.every((setting, index) => setting.section === SECTION_ORDER[index]);
}

export function resetSectionOrder(sections: readonly SectionSetting[]): SectionSetting[] {
  const visibility = new Map<Section, boolean>();
  for (const setting of sections) {
    if (!visibility.has(setting.section)) visibility.set(setting.section, setting.visible);
  }
  return SECTION_ORDER.map((section) => ({
    section,
    visible: visibility.get(section) ?? true,
  }));
}

export function moveSection(
  sections: readonly SectionSetting[],
  section: Section,
  direction: -1 | 1,
): SectionSetting[] {
  const index = sections.findIndex((setting) => setting.section === section);
  const target = index + direction;
  if (index < 0 || target < 0 || target >= sections.length) return sections.slice();
  const next = sections.slice();
  const moving = next[index];
  const other = next[target];
  if (moving === undefined || other === undefined) return sections.slice();
  next[index] = other;
  next[target] = moving;
  return next;
}

export function setSectionVisible(
  sections: readonly SectionSetting[],
  section: Section,
  visible: boolean,
): SectionSetting[] {
  return sections.map((setting) =>
    setting.section === section ? { ...setting, visible } : setting,
  );
}

const ORDINALS = [
  "first",
  "second",
  "third",
  "fourth",
  "fifth",
  "sixth",
  "seventh",
  "eighth",
  "ninth",
  "tenth",
] as const;

export function ordinalWord(position: number): string {
  return ORDINALS[position - 1] ?? `${position}th`;
}

export function movedSectionAnnouncement(
  sections: readonly SectionSetting[],
  section: Section,
): string {
  const index = sections.findIndex((setting) => setting.section === section);
  if (index < 0) return "";
  return `${sectionName(section)} is now ${ordinalWord(index + 1)} of ${sections.length}`;
}
