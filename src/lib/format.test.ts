import { describe, expect, it } from "vitest";

import {
  avatarSeed,
  formatClock,
  formatExactTime,
  formatNumber,
  formatRelativeAgo,
  formatShortTime,
  formatStatusTime,
  initials,
  statusInfo,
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

describe("formatNumber", () => {
  it("adds commas over a thousand", () => {
    expect(formatNumber(999)).toBe("999");
    expect(formatNumber(1290)).toBe("1,290");
    expect(formatNumber(1234567)).toBe("1,234,567");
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

describe("statusInfo", () => {
  it.each([
    ["draft", "Draft", "draft"],
    ["in_review", "In review", "open"],
    ["changes_requested", "Changes requested", "changes"],
    ["approved", "Approved", "approved"],
    ["queued", "Queued", "queued"],
    ["merged", "Merged", "merged"],
    ["closed", "Closed", "closed"],
  ] as const)("describes %s", (status, label, tone) => {
    expect(statusInfo(status)).toEqual({ label, tone });
  });
});
