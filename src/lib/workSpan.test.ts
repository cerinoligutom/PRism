import { describe, expect, it } from "vitest";

import type { WorkSpan } from "@/api/types";
import { formatDay } from "./format";
import {
  barLabel,
  barWords,
  rangeLabel,
  spanSummary,
  startOfDay,
  workSpan,
  type WorkRange,
} from "./workSpan";

const RANGES: readonly WorkRange[] = ["week", "month", "quarter", "year"];

function local(y: number, month: number, day: number, hour = 12, minute = 0): number {
  return Math.floor(new Date(y, month, day, hour, minute).getTime() / 1000);
}

function midnight(y: number, month: number, day: number): number {
  return Math.floor(new Date(y, month, day).getTime() / 1000);
}

function edgeOffsets(range: WorkRange, y: number, m: number, d: number): number[] {
  if (range === "year") {
    return Array.from({ length: 13 }, (_, index) => local(y, m - 11 + index, 1, 0));
  }
  const parts = range === "week" ? 7 : range === "month" ? 30 : 13;
  const step = range === "quarter" ? 7 : 1;
  const first = d + 1 - parts * step;
  return Array.from({ length: parts + 1 }, (_, index) =>
    local(y, m, first + index * step, 0),
  );
}

function expectMidnights(span: WorkSpan): void {
  for (const edge of span.edges) {
    const date = new Date(edge * 1000);
    expect(date.getHours()).toBe(0);
    expect(date.getMinutes()).toBe(0);
    expect(date.getSeconds()).toBe(0);
    expect(edge).toBe(midnight(date.getFullYear(), date.getMonth(), date.getDate()));
  }
}

describe("workSpan", () => {
  it.each(RANGES)("gives %s local midnights on an ordinary day", (range) => {
    const span = workSpan(range, local(2026, 5, 15));
    const expected = edgeOffsets(range, 2026, 5, 15);
    expect(span.edges).toEqual(expected);
    expect(span.edges.length).toBe(range === "week" ? 8 : range === "month" ? 31 : range === "quarter" ? 14 : 13);
    expect(span.edges.at(-1)).toBe(
      range === "year" ? local(2026, 6, 1, 0) : local(2026, 5, 16, 0),
    );
    expectMidnights(span);
  });

  it.each(RANGES)("gives %s the right previous_from and parts", (range) => {
    const span = workSpan(range, local(2026, 5, 15, 18, 30));
    const first = span.edges[0] ?? 0;
    const expectedPrevious =
      range === "week"
        ? local(2026, 5, 2, 0)
        : range === "month"
          ? local(2026, 3, 17, 0)
          : range === "quarter"
            ? local(2025, 11, 16, 0)
            : local(2024, 6, 1, 0);
    expect(span.previous_from).toBe(expectedPrevious);
    expect(span.previous_from).toBeLessThan(first);
    if (range === "year") {
      expect(span.edges[0]).toBe(local(2025, 6, 1, 0));
    }
  });

  it.each(RANGES)("handles 1 January for %s", (range) => {
    const span = workSpan(range, local(2027, 0, 1, 0, 0));
    expect(span.edges).toEqual(edgeOffsets(range, 2027, 0, 1));
    expectMidnights(span);
    expect(span.edges.at(-1)).toBe(
      range === "year" ? local(2027, 1, 1, 0) : local(2027, 0, 2, 0),
    );
    if (range === "year") {
      expect(span.edges[0]).toBe(local(2026, 1, 1, 0));
      expect(span.edges.at(-1)).toBe(local(2027, 1, 1, 0));
      expect(span.previous_from).toBe(local(2025, 1, 1, 0));
    }
  });

  it.each(RANGES)("handles 31 March for %s", (range) => {
    const span = workSpan(range, local(2026, 2, 31, 23, 59));
    expect(span.edges).toEqual(edgeOffsets(range, 2026, 2, 31));
    expectMidnights(span);
    expect(span.edges.at(-1)).toBe(local(2026, 3, 1, 0));
  });

  it.each(RANGES)("handles 29 February for %s", (range) => {
    const span = workSpan(range, local(2024, 1, 29, 9, 0));
    expect(span.edges).toEqual(edgeOffsets(range, 2024, 1, 29));
    expectMidnights(span);
    expect(span.edges.at(-1)).toBe(local(2024, 2, 1, 0));
  });

  it("keeps local midnights over a daylight saving change", () => {
    const days: Array<[number, number, number]> = [];
    const start = new Date(2026, 0, 1);
    for (let index = 0; index < 366; index += 1) {
      const date = new Date(start.getFullYear(), start.getMonth(), start.getDate() + index);
      const next = new Date(date.getFullYear(), date.getMonth(), date.getDate() + 1);
      if (date.getTimezoneOffset() !== next.getTimezoneOffset()) {
        days.push([date.getFullYear(), date.getMonth(), date.getDate()]);
        days.push([next.getFullYear(), next.getMonth(), next.getDate()]);
      }
    }
    const checked = days.length > 0 ? days : [[2026, 2, 29], [2026, 9, 4]] as Array<[number, number, number]>;
    for (const [year, month, day] of checked) {
      for (const range of RANGES) {
        const span = workSpan(range, local(year, month, day));
        expectMidnights(span);
        expect(span.edges).toEqual(edgeOffsets(range, year, month, day));
        const first = span.edges[0] ?? 0;
        const firstDate = new Date(first * 1000);
        const expectedPrevious =
          range === "year"
            ? midnight(firstDate.getFullYear() - 1, firstDate.getMonth(), 1)
            : midnight(
                firstDate.getFullYear(),
                firstDate.getMonth(),
                firstDate.getDate() -
                  (range === "week" ? 7 : range === "month" ? 30 : 91),
              );
        expect(span.previous_from).toBe(expectedPrevious);
      }
    }
  });

  it("finds the start of a local day", () => {
    const at = local(2026, 5, 15, 23, 45);
    expect(startOfDay(at)).toBe(local(2026, 5, 15, 0));
  });

  it("labels each range's buttons", () => {
    expect(RANGES.map(rangeLabel)).toEqual(["7 days", "30 days", "3 months", "12 months"]);
  });
});

describe("spanSummary", () => {
  it("names the start and the comparison period", () => {
    const now = local(2026, 11, 25);
    const span = workSpan("month", now);
    expect(spanSummary("month", span, now, true)).toBe(
      "26 Nov to today, compared with the 30 days before",
    );
    expect(spanSummary("month", span, now, false)).toBe("26 Nov to today");
  });

  it.each([
    ["week", "the 7 days before"],
    ["quarter", "the 13 weeks before"],
    ["year", "the 12 months before"],
  ] as const)("names %s's comparison period", (range, words) => {
    const now = local(2026, 11, 24);
    const span = workSpan(range, now);
    const summary = spanSummary(range, span, now, true);
    expect(summary.endsWith(`compared with ${words}`)).toBe(true);
    expect(summary).toContain(`${formatDay(span.edges[0] ?? 0, now)} to today`);
  });
});

describe("barLabel", () => {
  it("labels every day of a week, with Today last", () => {
    const now = local(2026, 11, 24);
    const span = workSpan("week", now);
    const labels = span.edges.slice(0, -1).map((_, index) => barLabel("week", span, index, now));
    expect(labels).toEqual([
      "Fri 18",
      "Sat 19",
      "Sun 20",
      "Mon 21",
      "Tue 22",
      "Wed 23",
      "Today",
    ]);
  });

  it("labels every seventh day of a month, with Today last", () => {
    const now = local(2026, 11, 24);
    const span = workSpan("month", now);
    const labels = span.edges.slice(0, -1).map((_, index) => barLabel("month", span, index, now));
    expect(labels[29]).toBe("Today");
    expect(labels[22]).toBe("17 Dec");
    expect(labels[15]).toBe("10 Dec");
    expect(labels[8]).toBe("3 Dec");
    expect(labels[1]).toBe("26 Nov");
    expect(labels.filter((label) => label !== null)).toHaveLength(5);
    expect(labels[0]).toBeNull();
    expect(labels[2]).toBeNull();
  });

  it("labels every third week of a quarter, without Today", () => {
    const now = local(2026, 11, 24);
    const span = workSpan("quarter", now);
    const labels = span.edges.slice(0, -1).map((_, index) => barLabel("quarter", span, index, now));
    expect(labels.filter((label) => label !== null)).toEqual([
      "25 Sept",
      "16 Oct",
      "6 Nov",
      "27 Nov",
      "18 Dec",
    ]);
    expect(labels[12]).toBe("18 Dec");
    expect(labels[0]).toBe("25 Sept");
  });

  it("labels every month of a year", () => {
    const now = local(2026, 11, 24);
    const span = workSpan("year", now);
    const labels = span.edges.slice(0, -1).map((_, index) => barLabel("year", span, index, now));
    expect(labels).toEqual(["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"]);
  });
});

describe("barWords", () => {
  it("names a day without a year", () => {
    const now = local(2026, 11, 22);
    const week = workSpan("week", now);
    expect(barWords("week", week, 6)).toBe("Tue 22 Dec");
    const month = workSpan("month", local(2026, 11, 25));
    expect(barWords("month", month, 26)).toBe("Tue 22 Dec");
  });

  it("names a week or a range across months", () => {
    const quarter = workSpan("quarter", local(2026, 11, 24));
    const sameMonth = quarter.edges.slice(0, -1).findIndex((edge) => {
      const date = new Date(edge * 1000);
      return date.getDate() === 18 && date.getMonth() === 11;
    });
    expect(sameMonth).toBeGreaterThanOrEqual(0);
    expect(barWords("quarter", quarter, sameMonth)).toBe("18 to 24 Dec so far");

    const crossing: WorkSpan = {
      previous_from: local(2026, 10, 1),
      edges: [local(2026, 10, 28), local(2026, 11, 5), local(2026, 11, 12)],
    };
    expect(barWords("quarter", crossing, 0)).toBe("28 Nov to 4 Dec");
    expect(barWords("quarter", crossing, 1)).toBe("5 to 11 Dec so far");
  });

  it("names a month and the last one so far", () => {
    const now = local(2026, 11, 24);
    const year = workSpan("year", now);
    expect(barWords("year", year, 0)).toBe("January 2026");
    expect(barWords("year", year, 11)).toBe("December 2026 so far");
  });

  it("gives a week's days their day words", () => {
    const week = workSpan("week", local(2026, 11, 22));
    expect(barWords("week", week, 5)).toBe("Mon 21 Dec");
  });
});
