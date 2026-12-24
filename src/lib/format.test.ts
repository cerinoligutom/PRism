import { describe, expect, it } from "vitest";

import {
  avatarSeed,
  durationParts,
  durationText,
  formatClock,
  formatDay,
  formatDuration,
  formatExactTime,
  formatFiles,
  formatNumber,
  formatRelativeAgo,
  formatShortTime,
  formatStatusTime,
  initials,
  percentOf,
} from "./format";

const NOW = 2_000_000;

describe("formatShortTime", () => {
  it.each([
    [0, "now"],
    [59, "now"],
    [60, "1m"],
    [38 * 60, "38m"],
    [4 * 3600, "4h"],
    [2 * 86_400, "2d"],
    [3 * 7 * 86_400, "3w"],
    [5 * 30 * 86_400, "5mo"],
    [2 * 365 * 86_400, "2y"],
  ])("formats %i seconds ago as %s", (elapsed, expected) => {
    expect(formatShortTime(NOW - elapsed, NOW)).toBe(expected);
  });

  it("clamps timestamps in the future to now", () => {
    expect(formatShortTime(NOW + 500, NOW)).toBe("now");
  });
});

describe("formatRelativeAgo", () => {
  it("says just now near the present and adds ago otherwise", () => {
    expect(formatRelativeAgo(NOW - 10, NOW)).toBe("just now");
    expect(formatRelativeAgo(NOW - 38 * 60, NOW)).toBe("38m ago");
  });

  it("uses a plain dash for a missing timestamp", () => {
    expect(formatRelativeAgo(null, NOW)).toBe("-");
  });
});

describe("formatStatusTime", () => {
  it("reads open states as for and merged or closed as ago", () => {
    expect(formatStatusTime("in_review", NOW - 60, NOW)).toBe("for 1m");
    expect(formatStatusTime("changes_requested", NOW - 4 * 3600, NOW)).toBe("for 4h");
    expect(formatStatusTime("merged", NOW - 4 * 3600, NOW)).toBe("4h ago");
    expect(formatStatusTime("closed", NOW - 60, NOW)).toBe("1m ago");
  });

  it.each(["in_review", "merged"] as const)("says just now for a new %s", (status) => {
    expect(formatStatusTime(status, NOW - 10, NOW)).toBe("just now");
  });
});

describe("formatDuration", () => {
  it.each([
    [0, "0s"],
    [38, "38s"],
    [240, "4m"],
    [4 * 60 + 30, "4m 30s"],
    [3 * 3600, "3h"],
    [90 * 60, "1h 30m"],
    [2 * 86_400 + 4 * 3600, "2d 4h"],
    [2 * 86_400, "2d"],
    [6 * 86_400 + 23 * 3600, "6d 23h"],
    [7 * 86_400 + 5 * 3600, "7d"],
    [12 * 86_400 + 3600, "12d"],
    [59 * 86_400, "59d"],
    [60 * 86_400, "2mo"],
    [90 * 86_400, "3mo"],
    [365 * 86_400, "1y"],
    [2 * 365 * 86_400 - 86_400, "1y 11mo"],
    [2 * 365 * 86_400 + 7 * 30 * 86_400, "2y 7mo"],
    [5 * 365 * 86_400, "5y"],
  ])("formats %i seconds as %s", (seconds, expected) => {
    expect(formatDuration(seconds)).toBe(expected);
  });
});

describe("durationParts", () => {
  it.each([
    [2 * 86_400 + 4 * 3600, { main: "2d", rest: "4h" }],
    [2 * 86_400, { main: "2d", rest: null }],
    [4 * 60 + 30, { main: "4m", rest: null }],
    [38, { main: "38s", rest: null }],
  ])("splits %i seconds into its units", (seconds, expected) => {
    expect(durationParts(seconds)).toEqual(expected);
  });
});

describe("durationText", () => {
  it.each([
    [2 * 86_400 + 4 * 3600, "2d 4h"],
    [3600 + 11 * 60 + 40, "1h 11m"],
    [42 * 60 + 2, "42m"],
    [38, "38s"],
  ])("writes %i seconds without seconds behind minutes", (seconds, expected) => {
    expect(durationText(seconds)).toBe(expected);
  });
});

describe("formatFiles", () => {
  it("counts one file and several", () => {
    expect(formatFiles(1)).toBe("1 file");
    expect(formatFiles(1290)).toBe("1,290 files");
  });
});

describe("formatNumber", () => {
  it("adds commas over a thousand", () => {
    expect(formatNumber(999)).toBe("999");
    expect(formatNumber(1290)).toBe("1,290");
    expect(formatNumber(1234567)).toBe("1,234,567");
  });
});

describe("percentOf", () => {
  it.each([
    [0, 3, 0],
    [2, 3, 67],
    [3, 3, 100],
    [299, 300, 99],
    [1, 300, 1],
  ])("makes %i of %i %i percent", (part, whole, expected) => {
    expect(percentOf(part, whole)).toBe(expected);
  });
});

describe("formatExactTime", () => {
  it("formats the local date and time", () => {
    const stamp = new Date(2026, 0, 2, 15, 7, 0).getTime() / 1000;
    const text = formatExactTime(stamp);
    expect(text).toContain("2026");
    expect(text).toContain("3:07");
  });
});

describe("formatDay", () => {
  const now = new Date(2026, 11, 25, 12, 0, 0).getTime() / 1000;

  it("leaves this year out and names every other", () => {
    expect(formatDay(new Date(2026, 11, 22, 3, 12, 0).getTime() / 1000, now)).toBe("22 Dec");
    expect(formatDay(new Date(2025, 11, 22, 3, 12, 0).getTime() / 1000, now)).toBe("22 Dec 2025");
  });
});

describe("formatClock", () => {
  it("formats local time as HH:MM", () => {
    const stamp = new Date(2026, 0, 1, 14, 5, 0).getTime() / 1000;
    expect(formatClock(stamp)).toBe("14:05");
  });

  it("pads single digit hours and minutes", () => {
    const stamp = new Date(2026, 0, 1, 9, 7, 0).getTime() / 1000;
    expect(formatClock(stamp)).toBe("09:07");
  });
});

describe("initials", () => {
  it.each([
    ["ben-okafor", "BO"],
    ["ada", "AD"],
    ["you", "YO"],
    ["a-b-c", "AC"],
    ["", "?"],
  ])("turns %s into %s", (login, expected) => {
    expect(initials(login)).toBe(expected);
  });
});

describe("avatarSeed", () => {
  it("is stable and uses one of the eight palette slots", () => {
    expect(avatarSeed("ada")).toBe(avatarSeed("ada"));
    expect(avatarSeed("ada")).toMatch(/^av-[1-8]$/);
  });
});
