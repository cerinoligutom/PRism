import { describe, expect, it } from "vitest";

import type { Section, SectionSetting } from "@/api/types";
import {
  groupSections,
  SECTION_INFO,
  SECTION_ORDER,
  sectionExplanation,
  sectionName,
  summariseInbox,
} from "./sections";
import { makeTestRow } from "./testFixtures";

const ALL_VISIBLE: SectionSetting[] = SECTION_ORDER.map((section) => ({
  section,
  visible: true,
}));

describe("section copy", () => {
  it("names and explains every section", () => {
    expect(SECTION_INFO.needs_reply).toEqual({
      name: "Needs your reply",
      explanation: "Someone is waiting for your answer in a conversation.",
    });
    expect(SECTION_INFO.needs_review.explanation).toBe(
      "You were asked to review, or you haven't submitted your review.",
    );
    expect(SECTION_INFO.needs_action.explanation).toBe(
      "Yours, with changes requested, failed checks, conflicts, or a branch rule in the way.",
    );
    expect(SECTION_INFO.ready_to_merge.explanation).toBe(
      "Yours, and nothing is left but to merge it.",
    );
    expect(SECTION_INFO.team_review.name).toBe("Needs your teams' review");
    expect(SECTION_INFO.waiting.name).toBe("Waiting for review or checks");
    expect(SECTION_INFO.drafts.name).toBe("Your drafts");
    expect(SECTION_INFO.merging.explanation).toBe("Yours, and in the merge queue.");
    for (const section of SECTION_ORDER) {
      expect(sectionName(section)).toBe(SECTION_INFO[section].name);
      expect(sectionExplanation(section)).toBe(SECTION_INFO[section].explanation);
    }
  });
});

describe("groupSections", () => {
  const rows = [
    makeTestRow({ key: { account_id: 1, id: "a" }, section: "needs_review" }),
    makeTestRow({ key: { account_id: 1, id: "b" }, section: "needs_reply" }),
    makeTestRow({ key: { account_id: 1, id: "c" }, section: null }),
    makeTestRow({ key: { account_id: 1, id: "d" }, section: "needs_review" }),
  ];

  it("groups in the default order and keeps empty sections", () => {
    const groups = groupSections(rows, ALL_VISIBLE);
    expect(groups.map((group) => group.section)).toEqual([...SECTION_ORDER]);
    expect(groups[0]?.rows.map((row) => row.key.id)).toEqual(["b"]);
    expect(groups[1]?.rows.map((row) => row.key.id)).toEqual(["a", "d"]);
    expect(groups[2]?.rows).toEqual([]);
    expect(groups.every((group) => group.rows.every((row) => row.section !== null))).toBe(
      true,
    );
  });

  it("follows visibility and order from the settings", () => {
    const settings: SectionSetting[] = [
      { section: "needs_review", visible: true },
      { section: "needs_reply", visible: false },
      { section: "drafts", visible: true },
    ];
    const groups = groupSections(rows, settings);
    expect(groups.map((group) => group.section)).toEqual(["needs_review", "drafts"]);
    expect(groups[0]?.name).toBe("Needs your review");
    expect(groups[1]?.rows).toEqual([]);
  });

  it("ignores duplicate section entries in settings", () => {
    const settings: SectionSetting[] = [
      { section: "needs_review", visible: true },
      { section: "needs_review", visible: true },
    ];
    expect(groupSections(rows, settings).map((group) => group.section)).toEqual([
      "needs_review",
    ]);
  });
});

describe("summariseInbox", () => {
  const row = (section: Section | null) =>
    makeTestRow({ key: { account_id: 1, id: section ?? "none" }, section });

  it("counts what needs you against what waits for others", () => {
    const rows = [
      row("needs_reply"),
      row("needs_review"),
      row("needs_action"),
      row("ready_to_merge"),
      row("team_review"),
      row("waiting"),
      row("merging"),
      row("drafts"),
      row(null),
    ];
    expect(summariseInbox(rows)).toEqual({
      needYou: 5,
      waitForOthers: 2,
      text: "5 need you, 2 wait for others",
    });
  });

  it("uses the singular verb for one", () => {
    expect(summariseInbox([row("needs_review"), row("waiting")]).text).toBe(
      "1 needs you, 1 waits for others",
    );
  });

  it("handles an empty inbox", () => {
    expect(summariseInbox([]).text).toBe("0 need you, 0 wait for others");
  });
});
