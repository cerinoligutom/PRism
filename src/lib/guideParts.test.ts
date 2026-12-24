import { describe, expect, it } from "vitest";

import {
  guidePartLayout,
  type GuideLine,
  type GuideNumber,
  type GuidePartBoxes,
  type GuidePartLayout,
  type GuidePartRect,
} from "./guideParts";
import type { GuidePartId } from "./guide";

function box(left: number, top: number, width: number, height: number): GuidePartRect {
  return { left, top, width, height };
}

const WIDE: GuidePartBoxes = {
  new: box(46, 43, 7, 7),
  state: box(63, 45, 16, 16),
  title: box(89, 43, 400, 21),
  threads: box(700, 45, 132, 16),
  reviewers: box(852, 43, 112, 20),
  checks: box(984, 45, 70, 16),
  standing: box(46, 66, 130, 17),
  about: box(183, 68, 230, 18),
  asks: box(89, 90, 800, 50),
};

function numberFor(layout: GuidePartLayout, id: GuidePartId): GuideNumber | undefined {
  return layout.numbers.find((item) => item.id === id);
}

function lineFor(layout: GuidePartLayout, id: GuidePartId): GuideLine | undefined {
  return layout.lines.find((item) => item.id === id);
}

function center(number: GuideNumber): number {
  return number.left + 9;
}

describe("guidePartLayout", () => {
  it("puts the top numbers over their parts with lines down to them", () => {
    const layout = guidePartLayout(WIDE, false);
    expect(layout.numbers).toHaveLength(9);
    expect(numberFor(layout, "new")?.left).toBeCloseTo(46 + 3.5 - 9);
    expect(numberFor(layout, "new")?.top).toBe(4);
    expect(numberFor(layout, "state")?.left).toBeCloseTo(63 + 8 - 9);
    expect(numberFor(layout, "title")?.left).toBeCloseTo(89 + Math.min(200, 120) - 9);
    const stateLine = lineFor(layout, "state");
    expect(stateLine).toEqual({
      id: "state",
      left: (numberFor(layout, "state")?.left ?? 0) + 9 - 0.5,
      top: 24,
      width: 1,
      height: 45 - 2 - 24,
    });
    expect(stateLine?.top ?? 0).toBe(22 + 2);
    expect((stateLine?.top ?? 0) + (stateLine?.height ?? 0)).toBe(43);
  });

  it("caps the title's top number at 120px from its left edge", () => {
    const layout = guidePartLayout(
      { title: box(100, 43, 900, 21), new: box(46, 43, 7, 7) },
      false,
    );
    expect(center(numberFor(layout, "title") ?? { id: "title", left: 0, top: 0 })).toBe(220);
  });

  it("puts the label and the asks at the left edge with a line to each part", () => {
    const layout = guidePartLayout(WIDE, false);
    const standing = numberFor(layout, "standing");
    expect(standing).toEqual({ id: "standing", left: 0, top: 66 + 8.5 - 9 });
    expect(lineFor(layout, "standing")).toEqual({
      id: "standing",
      left: 20,
      top: 66 + 8.5 - 0.5,
      width: 46 - 24,
      height: 1,
    });
    const asks = numberFor(layout, "asks");
    expect(asks).toEqual({ id: "asks", left: 0, top: 90 + 12 - 9 });
    expect(lineFor(layout, "asks")).toEqual({
      id: "asks",
      left: 20,
      top: 90 + 12 - 0.5,
      width: 89 - 24,
      height: 1,
    });
  });

  it("puts about behind its right end with an 18px line and the number 26px behind", () => {
    const layout = guidePartLayout(WIDE, false);
    const right = 183 + 230;
    expect(lineFor(layout, "about")).toEqual({
      id: "about",
      left: right + 4,
      top: 68 + 9 - 0.5,
      width: 18,
      height: 1,
    });
    expect(numberFor(layout, "about")).toEqual({
      id: "about",
      left: right + 26,
      top: 68 + 9 - 9,
    });
  });

  it("outlines every part 3px bigger than the part at every side", () => {
    const layout = guidePartLayout(WIDE, false);
    expect(layout.outlines).toHaveLength(9);
    expect(layout.outlines.find((outline) => outline.id === "new")).toEqual({
      id: "new",
      left: 43,
      top: 40,
      width: 13,
      height: 13,
    });
  });

  it("keeps top numbers at least 20px apart when their parts are close", () => {
    const narrow: GuidePartBoxes = {
      new: box(46, 43, 7, 7),
      state: box(60, 45, 16, 16),
      title: box(80, 43, 40, 21),
      threads: box(120, 45, 40, 16),
      reviewers: box(160, 43, 30, 20),
      checks: box(190, 45, 20, 16),
    };
    const layout = guidePartLayout(narrow, false);
    const top = layout.numbers
      .filter((item) => item.top === 4)
      .sort((a, b) => center(a) - center(b));
    expect(top).toHaveLength(6);
    for (let index = 1; index < top.length; index += 1) {
      const previous = top[index - 1];
      const current = top[index];
      if (previous === undefined || current === undefined) throw new Error("missing number");
      expect(center(current) - center(previous)).toBeGreaterThanOrEqual(20);
    }
  });

  it("moves about to the left below the label when it is close to the threads", () => {
    const layout = guidePartLayout(
      {
        ...WIDE,
        about: box(183, 68, 430, 18),
        threads: box(640, 45, 132, 16),
      },
      false,
    );
    const standing = numberFor(layout, "standing");
    const asks = numberFor(layout, "asks");
    const about = numberFor(layout, "about");
    if (standing === undefined || asks === undefined || about === undefined) {
      throw new Error("missing number");
    }
    expect(threadsGap(layout)).toBeLessThan(50);
    expect(about.left).toBe(0);
    expect(about.top).toBeGreaterThan(standing.top);
    expect(Math.min(Math.abs(about.top - standing.top), Math.abs(about.top - asks.top))).toBeGreaterThanOrEqual(18);
    expect(lineFor(layout, "about")).toBeUndefined();
  });

  it("puts standing and about on top in compact density", () => {
    const layout = guidePartLayout(
      {
        ...WIDE,
        standing: box(250, 40, 110, 17),
        about: box(370, 40, 180, 16),
      },
      true,
    );
    for (const id of ["standing", "about"] as const) {
      expect(numberFor(layout, id)?.top).toBe(4);
      expect(lineFor(layout, id)?.width).toBe(1);
    }
    expect(numberFor(layout, "asks")?.left).toBe(0);
    expect(lineFor(layout, "asks")?.width).toBe(89 - 24);
    const top = layout.numbers
      .filter((item) => item.top === 4)
      .sort((a, b) => center(a) - center(b));
    expect(top).toHaveLength(8);
    for (let index = 1; index < top.length; index += 1) {
      const previous = top[index - 1];
      const current = top[index];
      if (previous === undefined || current === undefined) throw new Error("missing number");
      expect(center(current) - center(previous)).toBeGreaterThanOrEqual(20);
    }
  });

  it("keeps the fallback about number clear of the asks number", () => {
    const layout = guidePartLayout(
      {
        ...WIDE,
        about: box(183, 68, 430, 18),
        threads: box(640, 45, 132, 16),
        asks: box(89, 70, 800, 50),
      },
      false,
    );
    const about = numberFor(layout, "about");
    const asks = numberFor(layout, "asks");
    if (about === undefined || asks === undefined) throw new Error("missing number");
    expect(about.left).toBe(0);
    expect(about.top).toBe(asks.top + 22);
  });

  it("leaves out a part that isn't there", () => {
    const boxes: GuidePartBoxes = { ...WIDE };
    delete boxes.checks;
    delete boxes.standing;
    const layout = guidePartLayout(boxes, false);
    expect(numberFor(layout, "checks")).toBeUndefined();
    expect(lineFor(layout, "checks")).toBeUndefined();
    expect(layout.outlines.some((outline) => outline.id === "checks")).toBe(false);
    expect(numberFor(layout, "standing")).toBeUndefined();
    expect(numberFor(layout, "new")).toBeDefined();
    expect(numberFor(layout, "title")).toBeDefined();
  });

  it("returns nothing for no boxes", () => {
    expect(guidePartLayout({}, false)).toEqual({ numbers: [], lines: [], outlines: [] });
    expect(guidePartLayout({}, true)).toEqual({ numbers: [], lines: [], outlines: [] });
  });
});

function threadsGap(layout: GuidePartLayout): number {
  const about = layout.outlines.find((outline) => outline.id === "about");
  const threads = layout.outlines.find((outline) => outline.id === "threads");
  if (about === undefined || threads === undefined) throw new Error("missing outline");
  return threads.left - (about.left + about.width);
}
