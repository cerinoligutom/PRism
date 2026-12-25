import { describe, expect, it } from "vitest";

import { lineBlocks } from "./lines";

describe("lineBlocks", () => {
  it.each([
    [0, 0, 0, 0],
    [10, 0, 5, 0],
    [0, 10, 0, 5],
    [847, 203, 4, 1],
    [24, 612, 1, 4],
    [1, 9_999, 1, 4],
    [9_999, 1, 4, 1],
    [50, 50, 3, 2],
  ])("draws +%i -%i as %i green and %i red", (added, removed, green, red) => {
    const blocks = lineBlocks(added, removed);
    expect(blocks).toHaveLength(5);
    expect(blocks.filter((kind) => kind === "added")).toHaveLength(green);
    expect(blocks.filter((kind) => kind === "removed")).toHaveLength(red);
  });
});
