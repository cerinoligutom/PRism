import { describe, expect, it } from "vitest";

import type { HistoryStatus, WorkNumbers, WorkSpan, WorkStats } from "@/api/types";
import {
  chartScale,
  emptyWorkNumbers,
  emptyWorkStats,
  historyCompared,
  historyCovered,
  historyProblem,
  historyProgress,
  isWorkEmpty,
  knownSince,
  WORK_STAT_IDS,
  WORK_STATS,
  workTiles,
} from "./workStats";

function numbers(overrides: Partial<WorkNumbers> = {}): WorkNumbers {
  return { ...emptyWorkNumbers(), ...overrides };
}

function stats(now: Partial<WorkNumbers> = {}, before: Partial<WorkNumbers> = {}): WorkStats {
  return {
    now: numbers(now),
    before: numbers(before),
    parts: [],
    repositories: [],
    people: [],
    merged: [],
    reviewed: [],
  };
}

const SPAN: WorkSpan = {
  previous_from: 900,
  edges: [1000, 1100, 1200],
};

function history(overrides: Partial<HistoryStatus> = {}): HistoryStatus {
  return {
    account_id: 1,
    known_since: 500,
    refreshed_at: 1200,
    progress: null,
    problem: null,
    ...overrides,
  };
}

describe("workTiles", () => {
  it("makes the six tiles in order with their labels, tones and tooltips", () => {
    const tiles = workTiles(
      stats({ merged_first_try: 14, merged_after_review: 18 }),
      false,
    );
    expect(tiles.map((tile) => tile.id)).toEqual([
      "merged",
      "reviewed",
      "first_try",
      "merge_time",
      "first_review",
      "answer",
    ]);
    expect(tiles.map((tile) => tile.label)).toEqual([
      "Merged",
      "Reviewed",
      "Approved first try",
      "Time to merge",
      "First review after",
      "You review after",
    ]);
    expect(tiles.map((tile) => tile.tone)).toEqual([
      "merged",
      "review",
      "go",
      "merged",
      "moving",
      "talk",
    ]);
    expect(tiles[0]?.tooltip).toBe("Your pull requests that were merged.");
    expect(tiles[1]?.tooltip).toBe(
      "Other people's pull requests you reviewed, each counted once.",
    );
    expect(tiles[2]?.tooltip).toBe(
      "14 of 18 merged ones that someone else had reviewed went through without a request for changes.",
    );
    expect(tiles[3]?.tooltip).toBe(
      "Half of yours were merged faster than this, counted from when they were ready for review.",
    );
    expect(tiles[4]?.tooltip).toBe(
      "Half of yours got their first review sooner than this, counted from when they were ready for review.",
    );
    expect(tiles[5]?.tooltip).toBe(
      "Half of your reviews came sooner than this, counted from when someone asked you by name.",
    );
  });

  it("exports the stat order and their labels and tones for the guide", () => {
    expect(WORK_STAT_IDS).toEqual([
      "merged",
      "reviewed",
      "first_try",
      "merge_time",
      "first_review",
      "answer",
    ]);
    expect(WORK_STATS).toEqual({
      merged: { label: "Merged", tone: "merged" },
      reviewed: { label: "Reviewed", tone: "review" },
      first_try: { label: "Approved first try", tone: "go" },
      merge_time: { label: "Time to merge", tone: "merged" },
      first_review: { label: "First review after", tone: "moving" },
      answer: { label: "You review after", tone: "talk" },
    });
    expect(Object.keys(WORK_STATS)).toEqual([...WORK_STAT_IDS]);
  });

  it("shows a better up difference and a worse down difference", () => {
    const tiles = workTiles(
      stats(
        {
          merged: 23,
          merged_first_try: 14,
          merged_after_review: 18,
          merge_seconds: 100_800,
          first_review_seconds: 10_800,
          answer_seconds: 7200,
        },
        {
          merged: 18,
          merged_first_try: 18,
          merged_after_review: 25,
          merge_seconds: 122_400,
          first_review_seconds: 9000,
          answer_seconds: 7200,
        },
      ),
      true,
    );
    expect(tiles[0]?.value).toBe("23");
    expect(tiles[0]?.rest).toBeNull();
    expect(tiles[0]?.change).toMatchObject({
      direction: "up",
      amount: "5",
      from: "18",
      tone: "better",
      label: "up 5 from 18",
    });

    expect(tiles[2]?.value).toBe("78");
    expect(tiles[2]?.rest).toBe("%");
    expect(tiles[2]?.change).toMatchObject({
      direction: "up",
      amount: "6 points",
      from: "72%",
      tone: "better",
      label: "up 6 points from 72%",
    });

    expect(tiles[3]?.value).toBe("1d");
    expect(tiles[3]?.rest).toBe("4h");
    expect(tiles[3]?.change).toMatchObject({
      direction: "down",
      amount: "6h",
      from: "1d 10h",
      tone: "better",
      label: "down 6h from 1d 10h",
    });

    expect(tiles[4]?.value).toBe("3h");
    expect(tiles[4]?.rest).toBeNull();
    expect(tiles[4]?.change).toMatchObject({
      direction: "up",
      amount: "30m",
      from: "2h 30m",
      tone: "worse",
      label: "up 30m from 2h 30m",
    });

    expect(tiles[5]?.change).toMatchObject({
      direction: "same",
      amount: null,
      from: null,
      label: "same as before",
    });
  });

  it("counts the change of a share in points", () => {
    const tiles = workTiles(
      stats(
        { merged_first_try: 50, merged_after_review: 100 },
        { merged_first_try: 51, merged_after_review: 100 },
      ),
      true,
    );
    expect(tiles[2]?.change?.label).toBe("down 1 point from 51%");
  });

  it("gives the change of a time in both units, so that it adds up", () => {
    const tiles = workTiles(
      stats(
        { first_review_seconds: 4 * 3600 + 17 * 60 },
        { first_review_seconds: 1 * 3600 + 21 * 60 },
      ),
      true,
    );
    expect(tiles[4]?.change?.label).toBe("up 2h 56m from 1h 21m");
  });

  it("keeps fewer merged or reviewed out of the warning colour", () => {
    const tiles = workTiles(
      stats({ merged: 10, reviewed: 41 }, { merged: 18, reviewed: 44 }),
      true,
    );
    expect(tiles[0]?.change).toMatchObject({
      direction: "down",
      amount: "8",
      from: "18",
      tone: "even",
      label: "down 8 from 18",
    });
    expect(tiles[1]?.change).toMatchObject({
      direction: "down",
      amount: "3",
      from: "44",
      tone: "even",
      label: "down 3 from 44",
    });
  });

  it("marks a slower first review and a slower answer as worse", () => {
    const tiles = workTiles(
      stats(
        { first_review_seconds: 12_600, answer_seconds: 10_800 },
        { first_review_seconds: 9000, answer_seconds: 3600 },
      ),
      true,
    );
    expect(tiles[4]?.change).toMatchObject({
      direction: "up",
      amount: "1h",
      from: "2h 30m",
      tone: "worse",
    });
    expect(tiles[5]?.change).toMatchObject({
      direction: "up",
      amount: "2h",
      from: "1h",
      tone: "worse",
    });
  });

  it("leaves the comparison line empty when there is nothing to compare", () => {
    const tiles = workTiles(stats({ merged: 4, merge_seconds: 3600 }), false);
    expect(tiles.every((tile) => tile.change === null)).toBe(true);
  });

  it("shows a dash and no comparison when a value is missing", () => {
    const tiles = workTiles(
      stats(
        { merged_after_review: 0, merged_first_try: 0, merge_seconds: null },
        { merged_after_review: 10, merged_first_try: 8, merge_seconds: 3600 },
      ),
      true,
    );
    expect(tiles[2]?.value).toBe("-");
    expect(tiles[2]?.rest).toBeNull();
    expect(tiles[2]?.change).toBeNull();
    expect(tiles[3]?.value).toBe("-");
    expect(tiles[3]?.rest).toBeNull();
    expect(tiles[3]?.change).toBeNull();
  });

  it("shows a dash when the time before has no value", () => {
    const tiles = workTiles(
      stats({ first_review_seconds: 3600 }, { first_review_seconds: null }),
      true,
    );
    expect(tiles[4]?.value).toBe("1h");
    expect(tiles[4]?.change).toBeNull();
  });
});

describe("isWorkEmpty", () => {
  it("is empty when nothing happened in that time", () => {
    expect(isWorkEmpty(emptyWorkStats(SPAN))).toBe(true);
  });

  it.each(["opened", "closed"] as const)("isn't empty when something was %s", (kind) => {
    expect(isWorkEmpty(stats({ [kind]: 1 }))).toBe(false);
  });
});

describe("chartScale", () => {
  it.each([
    [0, [0]],
    [1, [0, 1]],
    [4, [0, 1, 2, 3, 4]],
    [5, [0, 2, 4, 6]],
    [9, [0, 5, 10]],
    [37, [0, 10, 20, 30, 40]],
    [240, [0, 100, 200, 300]],
  ] as const)("scales a max of %i to %j", (max, expected) => {
    expect(chartScale(max)).toEqual(expected);
  });
});

describe("knownSince", () => {
  it("takes the latest known_since for all accounts", () => {
    expect(
      knownSince(
        [
          history({ account_id: 1, known_since: 100 }),
          history({ account_id: 2, known_since: 400 }),
        ],
        null,
      ),
    ).toBe(400);
  });

  it("takes only the chosen account", () => {
    expect(
      knownSince(
        [
          history({ account_id: 1, known_since: 100 }),
          history({ account_id: 2, known_since: 400 }),
        ],
        1,
      ),
    ).toBe(100);
  });

  it("returns null when any relevant status is unknown", () => {
    expect(
      knownSince(
        [
          history({ account_id: 1, known_since: 100 }),
          history({ account_id: 2, known_since: null }),
        ],
        null,
      ),
    ).toBeNull();
    expect(
      knownSince(
        [
          history({ account_id: 1, known_since: 100 }),
          history({ account_id: 2, known_since: null }),
        ],
        1,
      ),
    ).toBe(100);
  });

  it("returns null without a status", () => {
    expect(knownSince([], null)).toBeNull();
    expect(knownSince([history({ account_id: 1 })], 2)).toBeNull();
  });
});

describe("coverage", () => {
  it("is covered at or before the first edge", () => {
    expect(historyCovered(1000, SPAN)).toBe(true);
    expect(historyCovered(1001, SPAN)).toBe(false);
    expect(historyCovered(null, SPAN)).toBe(false);
  });

  it("is compared at or before previous_from", () => {
    expect(historyCompared(900, SPAN)).toBe(true);
    expect(historyCompared(901, SPAN)).toBe(false);
    expect(historyCompared(null, SPAN)).toBe(false);
  });
});

describe("history loading and problems", () => {
  it("adds up progress across accounts", () => {
    const statuses = [
      history({ account_id: 1, progress: { done: 120, total: 525 } }),
      history({ account_id: 2, progress: { done: 30, total: 75 } }),
      history({ account_id: 3 }),
    ];
    expect(historyProgress(statuses, null)).toEqual({
      loading: true,
      done: 150,
      total: 600,
    });
    expect(historyProgress(statuses, 1)).toEqual({
      loading: true,
      done: 120,
      total: 525,
    });
    expect(historyProgress([history()], null)).toEqual({
      loading: false,
      done: 0,
      total: 0,
    });
  });

  it("picks the most important problem of the relevant accounts", () => {
    const statuses = [
      history({ account_id: 1, problem: "unexpected" }),
      history({ account_id: 2, problem: "offline" }),
      history({ account_id: 3, problem: "signed_out" }),
    ];
    expect(historyProblem(statuses, null)).toBe("signed_out");
    expect(historyProblem(statuses, 1)).toBe("unexpected");
    expect(historyProblem(statuses, 4)).toBeNull();
  });
});
