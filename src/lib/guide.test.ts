import { describe, expect, it } from "vitest";

import { ASK_ICONS, ASK_TONE } from "./askIcons";
import {
  GUIDE_ASKS,
  GUIDE_ASK_BOXES,
  GUIDE_CHECKS,
  GUIDE_CHECK_ORDER,
  GUIDE_CHECK_SKIPPED,
  GUIDE_PANE_STATS,
  GUIDE_PARTS,
  GUIDE_PART_ORDER,
  GUIDE_REVIEWERS,
  GUIDE_REVIEWER_ORDER,
  GUIDE_SECTIONS,
  GUIDE_STANDINGS,
  GUIDE_STANDING_ORDER,
  GUIDE_STATES,
  GUIDE_STATE_ORDER,
  GUIDE_THREADS,
  GUIDE_THREAD_ORDER,
  GUIDE_TONES,
  GUIDE_TONE_ORDER,
  GUIDE_WORK_BOXES,
  GUIDE_WORK_STATS,
  guideAskEntry,
  guideNewSeen,
  guideReviewerEntry,
  plainGuideText,
  splitGuideText,
} from "./guide";
import { WORK_STAT_IDS } from "./workStats";
import type { AskKind } from "@/api/types";

describe("splitGuideText", () => {
  it.each([
    ["", []],
    ["plain text", [{ text: "plain text", bold: false }]],
    ["a **bold** word", [
      { text: "a ", bold: false },
      { text: "bold", bold: true },
      { text: " word", bold: false },
    ]],
    ["**one** and **two**", [
      { text: "one", bold: true },
      { text: " and ", bold: false },
      { text: "two", bold: true },
    ]],
    ["**start**", [{ text: "start", bold: true }]],
    ["**unclosed", [{ text: "**unclosed", bold: false }]],
  ])("splits %j", (input, expected) => {
    expect(splitGuideText(input)).toEqual(expected);
  });
});

describe("plainGuideText", () => {
  it.each([
    ["plain text", "plain text"],
    ["**one** and **two**", "one and two"],
    ["**unclosed", "**unclosed"],
  ])("drops the markers of %j", (input, expected) => {
    expect(plainGuideText(input)).toBe(expected);
  });
});

describe("guide maps", () => {
  it("covers every kind of every map, in the declared order", () => {
    expect(Object.keys(GUIDE_STATES).sort()).toEqual([...GUIDE_STATE_ORDER].sort());
    expect(Object.keys(GUIDE_STANDINGS).sort()).toEqual([...GUIDE_STANDING_ORDER].sort());
    expect(Object.keys(GUIDE_REVIEWERS).sort()).toEqual([...GUIDE_REVIEWER_ORDER].sort());
    expect(Object.keys(GUIDE_CHECKS).sort()).toEqual([...GUIDE_CHECK_ORDER].sort());
    expect(Object.keys(GUIDE_THREADS).sort()).toEqual([...GUIDE_THREAD_ORDER].sort());
    expect(Object.keys(GUIDE_TONES).sort()).toEqual([...GUIDE_TONE_ORDER].sort());
    expect(Object.keys(GUIDE_PARTS).sort()).toEqual([...GUIDE_PART_ORDER].sort());
  });

  it("points every like at a kind with the same icon and tone", () => {
    for (const kind of Object.keys(ASK_ICONS) as AskKind[]) {
      const entry = guideAskEntry(kind);
      expect(entry.short.length).toBeGreaterThan(0);
      const raw = GUIDE_ASKS[kind];
      if ("like" in raw) {
        expect(ASK_ICONS[kind]).toBe(ASK_ICONS[raw.like]);
        expect(ASK_TONE[kind]).toBe(ASK_TONE[raw.like]);
      }
    }
    expect(guideReviewerEntry("dismissed")).toEqual(guideReviewerEntry("pending"));
  });

  it("puts every ask kind without like in exactly one box", () => {
    const kinds = GUIDE_ASK_BOXES.flatMap((box) => box.kinds);
    expect(new Set(kinds).size).toBe(kinds.length);
    for (const kind of kinds) {
      const entry = GUIDE_ASKS[kind];
      expect("like" in entry).toBe(false);
    }
    const withoutLike = (Object.keys(ASK_ICONS) as AskKind[]).filter(
      (kind) => !("like" in GUIDE_ASKS[kind]),
    );
    expect([...new Set(kinds)].sort()).toEqual(withoutLike.sort());
  });

  it("keeps every short name to one to four words", () => {
    const entries = [
      ...Object.values(GUIDE_STATES),
      ...GUIDE_ASK_BOXES.flatMap((box) => box.kinds.map(guideAskEntry)),
      ...Object.values(GUIDE_THREADS),
      ...GUIDE_REVIEWER_ORDER.filter((kind) => !("like" in GUIDE_REVIEWERS[kind])).map(
        guideReviewerEntry,
      ),
      ...Object.values(GUIDE_CHECKS),
      GUIDE_CHECK_SKIPPED,
    ];
    for (const entry of entries) {
      expect(entry.short.split(/\s+/).length).toBeGreaterThanOrEqual(1);
      expect(entry.short.split(/\s+/).length).toBeLessThanOrEqual(4);
    }
  });

  it("has all the sections with their jump entries and headings", () => {
    expect(GUIDE_SECTIONS.map((section) => section.jump)).toEqual([
      "A row",
      "State",
      "What it asks of you",
      "New and seen",
      "Threads and reviews",
      "Sections",
      "Colours",
      "Opened",
      "Stats",
    ]);
    expect(GUIDE_SECTIONS.map((section) => section.heading)).toEqual([
      "A row, part by part",
      "State",
      "What it asks of you",
      "New and seen",
      "Threads, reviewers and checks",
      "Sections of the inbox",
      "Colours",
      "An opened pull request",
      "Stats about your work",
    ]);
  });

  it("explains every stat of the Stats page once, in the page's order", () => {
    expect(GUIDE_WORK_BOXES.flatMap((box) => box.stats)).toEqual([...WORK_STAT_IDS]);
    expect(Object.keys(GUIDE_WORK_STATS)).toEqual([...WORK_STAT_IDS]);
  });

  it("has every new and seen line and every pane stat", () => {
    for (const os of ["macos", "windows", "linux"] as const) {
      expect(guideNewSeen(os).map((line) => line.id)).toEqual([
        "new",
        "number",
        "icon",
        "seen",
      ]);
    }
    expect(Object.keys(GUIDE_PANE_STATS)).toHaveLength(8);
  });

  it.each([
    [
      "macos",
      "in the menu bar",
      "A click lists these pull requests",
      "right click",
    ],
    [
      "windows",
      "next to the clock",
      "A right click lists these pull requests",
      "A click lists",
    ],
    [
      "linux",
      "in the top bar or panel",
      "A right click lists these pull requests",
      "A click lists",
    ],
  ] as const)(
    "has the right icon words on %s",
    (os, place, clickWords, absentWords) => {
      const line = guideNewSeen(os).find((entry) => entry.id === "icon");
      expect(line?.text).toBe(
        `**The icon** ${place} shows the same number. ${clickWords}, and the ones that wait for you.`,
      );
      expect(line?.text).not.toContain(absentWords);
    },
  );

  it("says the icon goes with the other signs in the new and seen intro", () => {
    const intro = GUIDE_SECTIONS.find((section) => section.id === "new-seen")?.intro;
    expect(intro).toContain("The dot");
    expect(intro).toContain("the number on the app icon");
    expect(intro).toContain("notifications");
    expect(intro).toContain("icon");
    expect(intro).toContain("go together");
  });
});
