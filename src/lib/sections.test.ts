import { describe, expect, it } from "vitest";

import type { Section, SectionSetting } from "@/api/types";
import {
  emptySectionsText,
  groupSections,
  SECTION_INFO,
  SECTION_ORDER,
  sectionExplanation,
  sectionName,
  splitOlderRows,
  summariseInbox,
} from "./sections";
import { makeTestAsk, makeTestRow } from "./testFixtures";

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
  it("puts pull requests that asked at the same moment in the order of their numbers", () => {
    const stack = [12, 10, 11].map((number) =>
      makeTestRow({
        key: { account_id: 1, id: `pr-${number}` },
        number,
        section: "needs_review",
        updated_at: 5_000 + number,
        asks: [makeTestAsk({ key: `ask-${number}`, kind: "review_requested", at: 4_000 })],
      }),
    );
    const groups = groupSections(stack, [{ section: "needs_review", visible: true }]);
    expect(groups[0]?.rows.map((row) => row.number)).toEqual([10, 11, 12]);
  });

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

  it("starts with what was asked of you last, whatever else happened since", () => {
    const row = (id: string, updated_at: number, asked: readonly number[]) =>
      makeTestRow({
        key: { account_id: 1, id },
        section: "needs_reply",
        updated_at,
        asks: asked.map((at) => makeTestAsk({ key: `${id}-${at}`, at })),
      });
    const [group] = groupSections(
      [row("label changed", 900, [100]), row("two asks", 800, [50, 700]), row("reply", 600, [600])],
      ALL_VISIBLE,
    );
    expect(group?.rows.map((item) => item.key.id)).toEqual(["two asks", "reply", "label changed"]);
  });

  it("goes by the last update where nothing is asked of you", () => {
    const row = (id: string, updated_at: number) =>
      makeTestRow({ key: { account_id: 1, id }, section: "waiting", updated_at });
    const groups = groupSections([row("old", 100), row("new", 900)], ALL_VISIBLE);
    const waiting = groups.find((group) => group.section === "waiting");
    expect(waiting?.rows.map((item) => item.key.id)).toEqual(["new", "old"]);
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
    expect(summariseInbox([]).text).toBe("");
  });

  it("leaves out a count that is zero", () => {
    expect(summariseInbox([row("needs_reply"), row("needs_review")]).text).toBe(
      "2 need you",
    );
    expect(summariseInbox([row("waiting")]).text).toBe("1 waits for others");
  });
});

describe("splitOlderRows", () => {
  const now = 2_000_000;
  const day = 86_400;
  const row = (id: string, updatedDaysAgo: number, isNew = false) =>
    makeTestRow({
      key: { account_id: 1, id },
      updated_at: now - updatedDaysAgo * day,
      is_new: isNew,
    });

  it("folds rows without an update for recent_days, unless they are new", () => {
    const rows = [
      row("fresh", 2),
      row("old", 31),
      row("old-new", 40, true),
    ];
    const split = splitOlderRows(rows, 30, now);
    expect(split.recent.map((item) => item.key.id)).toEqual(["fresh", "old-new"]);
    expect(split.older.map((item) => item.key.id)).toEqual(["old"]);
  });

  it("shows everything when recent_days is off", () => {
    const rows = [row("fresh", 2), row("old", 400)];
    const split = splitOlderRows(rows, 0, now);
    expect(split.recent).toHaveLength(2);
    expect(split.older).toEqual([]);
  });
});

describe("emptySectionsText", () => {
  it("names one, two or more empty sections", () => {
    expect(emptySectionsText([])).toBe("");
    expect(emptySectionsText(["merging"])).toBe("Empty: Merging");
    expect(emptySectionsText(["merging", "team_review"])).toBe(
      "Empty: Merging and Needs your teams' review",
    );
    expect(emptySectionsText(["drafts", "waiting", "merging"])).toBe(
      "Empty: Your drafts, Waiting for review or checks and Merging",
    );
  });
});
