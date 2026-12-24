import { describe, expect, it } from "vitest";

import type { SectionSetting } from "@/api/types";
import { SECTION_ORDER } from "@/lib/sections";
import {
  archiveDaysChoices,
  isDefaultSectionOrder,
  moveSection,
  movedSectionAnnouncement,
  ordinalWord,
  recentDaysChoices,
  resetSectionOrder,
  setSectionVisible,
  syncIntervalChoices,
} from "./settingsChoices";

function sections(): SectionSetting[] {
  return SECTION_ORDER.map((section) => ({ section, visible: true }));
}

describe("section order", () => {
  it("moves one step and keeps the switches", () => {
    const input = sections();
    input[2] = { section: "needs_action", visible: false };
    const moved = moveSection(input, "needs_action", -1);
    expect(moved.map((item) => item.section).slice(0, 3)).toEqual([
      "needs_reply",
      "needs_action",
      "needs_review",
    ]);
    expect(moved[1]?.visible).toBe(false);
  });

  it("does not move the first up or the last down", () => {
    const input = sections();
    expect(moveSection(input, "needs_reply", -1).map((item) => item.section)).toEqual(
      SECTION_ORDER,
    );
    expect(moveSection(input, "merging", 1).map((item) => item.section)).toEqual(
      SECTION_ORDER,
    );
  });

  it("knows the usual order and resets only the order", () => {
    const hidden = sections().map((item) =>
      item.section === "drafts" ? { ...item, visible: false } : item,
    );
    expect(isDefaultSectionOrder(hidden)).toBe(true);
    const changed = moveSection(hidden, "merging", -1);
    expect(isDefaultSectionOrder(changed)).toBe(false);
    const reset = resetSectionOrder(changed);
    expect(reset.map((item) => item.section)).toEqual(SECTION_ORDER);
    expect(reset.find((item) => item.section === "drafts")?.visible).toBe(false);
  });

  it("hides a section without reordering", () => {
    const next = setSectionVisible(sections(), "team_review", false);
    expect(next.find((item) => item.section === "team_review")?.visible).toBe(false);
    expect(next.map((item) => item.section)).toEqual(SECTION_ORDER);
  });

  it("announces the new position", () => {
    const input = moveSection(sections(), "needs_action", -1);
    expect(movedSectionAnnouncement(input, "needs_action")).toBe(
      "Needs action is now second of 8",
    );
    expect(ordinalWord(1)).toBe("first");
    expect(ordinalWord(8)).toBe("eighth");
  });
});

describe("number choices", () => {
  it("offers the usual folding, archiving and sync choices", () => {
    expect(recentDaysChoices(30).map((choice) => choice.value)).toEqual([
      7, 14, 30, 60, 90, 0,
    ]);
    expect(recentDaysChoices(30).at(-1)?.label).toBe("Never");
    expect(archiveDaysChoices(30).map((choice) => choice.label)).toEqual([
      "After 7 days",
      "After 14 days",
      "After 30 days",
      "After 90 days",
      "Never",
    ]);
    expect(syncIntervalChoices(60).map((choice) => choice.label)).toEqual([
      "Every 30 seconds",
      "Every minute",
      "Every 2 minutes",
      "Every 5 minutes",
      "Every 15 minutes",
      "Every 30 minutes",
      "Every hour",
      "Only when I ask",
    ]);
  });

  it("includes a saved value that is not one of the usual choices", () => {
    const recent = recentDaysChoices(45);
    expect(recent.map((choice) => choice.value)).toEqual([7, 14, 30, 45, 60, 90, 0]);
    expect(recent.find((choice) => choice.value === 45)?.label).toBe("After 45 days");

    const archive = archiveDaysChoices(45);
    expect(archive.map((choice) => choice.value)).toEqual([7, 14, 30, 45, 90, 0]);

    const sync = syncIntervalChoices(45);
    expect(sync.map((choice) => choice.value)).toEqual([
      30, 45, 60, 120, 300, 900, 1800, 3600, 0,
    ]);
    expect(sync.find((choice) => choice.value === 45)?.label).toBe(
      "Every 45 seconds",
    );
  });
});
