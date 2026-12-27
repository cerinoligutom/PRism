import { describe, expect, it } from "vitest";

import {
  limitOffset,
  moveItem,
  placeAt,
  roomFor,
  scrollSpeed,
  type RowBox,
} from "./reorder";

const EQUAL: readonly RowBox[] = [
  { top: 0, height: 40 },
  { top: 40, height: 40 },
  { top: 80, height: 40 },
  { top: 120, height: 40 },
];
const GAPPED: readonly RowBox[] = [
  { top: 0, height: 40 },
  { top: 48, height: 40 },
  { top: 96, height: 40 },
  { top: 144, height: 40 },
];
const MIXED: readonly RowBox[] = [
  { top: 0, height: 30 },
  { top: 36, height: 50 },
  { top: 92, height: 20 },
  { top: 118, height: 40 },
];
const ONE: readonly RowBox[] = [{ top: 10, height: 30 }];
const OFFSET: readonly RowBox[] = [
  { top: 10, height: 40 },
  { top: 58, height: 40 },
  { top: 106, height: 40 },
];

describe("moveItem", () => {
  it.each([
    ["forward", ["a", "b", "c", "d"], 0, 2, ["b", "c", "a", "d"]],
    ["backward", ["a", "b", "c", "d"], 3, 0, ["d", "a", "b", "c"]],
    ["to the end", ["a", "b", "c", "d"], 1, 3, ["a", "c", "d", "b"]],
    ["to the start", ["a", "b", "c", "d"], 2, 0, ["c", "a", "b", "d"]],
    ["onto itself", ["a", "b", "c", "d"], 2, 2, ["a", "b", "c", "d"]],
    ["from below zero", ["a", "b", "c"], -1, 1, ["a", "b", "c"]],
    ["from past the end", ["a", "b", "c"], 3, 1, ["a", "b", "c"]],
    ["to below zero", ["a", "b", "c"], 1, -1, ["a", "b", "c"]],
    ["to past the end", ["a", "b", "c"], 1, 3, ["a", "b", "c"]],
    ["one item", ["a"], 0, 0, ["a"]],
    ["no items", [], 0, 0, []],
  ])("moves %s", (_name, items, from, to, expected) => {
    expect(moveItem(items, from, to)).toEqual(expected);
  });

  it("leaves the input alone", () => {
    const items = ["a", "b", "c"];
    const moved = moveItem(items, 0, 2);
    expect(items).toEqual(["a", "b", "c"]);
    expect(moved).not.toBe(items);
  });
});

describe("limitOffset", () => {
  it.each([
    ["equal", EQUAL, 0, 200, 120],
    ["equal past the first place", EQUAL, 0, -10, 0],
    ["equal up from the second", EQUAL, 1, -100, -40],
    ["equal down from the second", EQUAL, 1, 500, 80],
    ["equal down from the last", EQUAL, 3, 10, 0],
    ["with a gap", GAPPED, 0, 200, 144],
    ["with a gap upward", GAPPED, 3, -200, -144],
    ["different heights down", MIXED, 1, 100, 72],
    ["different heights up", MIXED, 1, -100, -36],
    ["different heights from the third", MIXED, 2, 100, 46],
    ["not starting at zero", OFFSET, 0, 500, 96],
    ["not starting at zero in the middle", OFFSET, 1, 500, 48],
    ["not starting at zero upward", OFFSET, 1, -500, -48],
    ["one row", ONE, 0, 99, 0],
    ["one row upward", ONE, 0, -99, 0],
    ["missing row above", EQUAL, -1, 25, 25],
    ["missing row below", EQUAL, 4, -25, -25],
  ])("limits %s", (_name, rows, from, offset, expected) => {
    expect(limitOffset(rows, from, offset)).toBe(expected);
  });
});

describe("placeAt", () => {
  it.each([
    ["equal at rest", EQUAL, 1, 0, 1],
    ["equal just before the next middle", EQUAL, 0, 19.9, 0],
    ["equal just after the next middle", EQUAL, 0, 20.1, 1],
    ["equal just before the previous middle", EQUAL, 1, -19.9, 1],
    ["equal just after the previous middle", EQUAL, 1, -20.1, 0],
    ["gapped just before the next middle", GAPPED, 0, 27.9, 0],
    ["gapped just after the next middle", GAPPED, 0, 28.1, 1],
    ["gapped just before the previous middle", GAPPED, 1, -27.9, 1],
    ["gapped just after the previous middle", GAPPED, 1, -28.1, 0],
    ["gapped past two", GAPPED, 0, 80, 2],
    ["gapped past the end", GAPPED, 0, 200, 3],
    ["gapped before the start", GAPPED, 3, -200, 0],
    ["equal past the end", EQUAL, 3, 50, 3],
    ["equal before the start", EQUAL, 0, -50, 0],
    ["different heights down one", MIXED, 0, 31.1, 1],
    ["different heights at the next middle", MIXED, 0, 31, 0],
    ["different heights down two", MIXED, 0, 72.1, 2],
    ["different heights at the second middle", MIXED, 0, 72, 1],
    ["different heights down three", MIXED, 0, 108.1, 3],
    ["different heights from the middle down", MIXED, 1, 16.1, 2],
    ["different heights from the middle down two", MIXED, 1, 52.1, 3],
    ["different heights up one", MIXED, 2, -31.1, 1],
    ["different heights at the previous middle", MIXED, 2, -31, 2],
    ["different heights up two", MIXED, 2, -77.1, 0],
    ["one row down", ONE, 0, 200, 0],
    ["one row up", ONE, 0, -200, 0],
    ["missing row above", EQUAL, -1, 50, -1],
    ["missing row below", EQUAL, 4, 50, 4],
  ])("places %s", (_name, rows, from, offset, expected) => {
    expect(placeAt(rows, from, offset)).toBe(expected);
  });
});

describe("roomFor", () => {
  it.each([
    ["equal down", EQUAL, 0, 2, 0, 0],
    ["equal down first", EQUAL, 0, 2, 1, -40],
    ["equal down last", EQUAL, 0, 2, 2, -40],
    ["equal down outside", EQUAL, 0, 2, 3, 0],
    ["equal up first", EQUAL, 2, 0, 0, 40],
    ["equal up last", EQUAL, 2, 0, 1, 40],
    ["equal up held", EQUAL, 2, 0, 2, 0],
    ["equal up outside", EQUAL, 2, 0, 3, 0],
    ["gapped down", GAPPED, 0, 3, 1, -48],
    ["gapped down last", GAPPED, 0, 3, 3, -48],
    ["gapped up", GAPPED, 3, 0, 2, 48],
    ["different heights down", MIXED, 1, 3, 2, -56],
    ["different heights down last", MIXED, 1, 3, 3, -56],
    ["different heights up", MIXED, 3, 1, 1, 46],
    ["different heights up first", MIXED, 3, 1, 2, 46],
    ["different heights down from the first", MIXED, 0, 3, 1, -36],
    ["same place", EQUAL, 1, 1, 1, 0],
    ["same place neighbour", EQUAL, 1, 1, 2, 0],
    ["index past the end", EQUAL, 0, 2, 4, 0],
    ["index below zero", EQUAL, 0, 2, -1, 0],
    ["from past the end", EQUAL, 4, 2, 1, 0],
    ["to below zero", EQUAL, 0, -1, 1, 0],
    ["one row", ONE, 0, 0, 0, 0],
  ])("rooms %s", (_name, rows, from, to, index, expected) => {
    expect(roomFor(rows, from, to, index)).toBe(expected);
  });
});

describe("scrollSpeed", () => {
  it.each([
    ["middle", 350, 100, 600, 0],
    ["top of the middle", 148, 100, 600, 0],
    ["bottom of the middle", 552, 100, 600, 0],
    ["top edge", 100, 100, 600, -600],
    ["above the box", 0, 100, 600, -600],
    ["far above the box", -20, 100, 600, -600],
    ["bottom edge", 600, 100, 600, 600],
    ["below the box", 700, 100, 600, 600],
    ["halfway up the top edge", 124, 100, 600, -300],
    ["halfway down the bottom edge", 576, 100, 600, 300],
    ["a quarter up", 136, 100, 600, -150],
    ["a quarter down", 564, 100, 600, 150],
    ["short middle", 145, 100, 190, 0],
    ["short top of the middle", 130, 100, 190, 0],
    ["short bottom of the middle", 160, 100, 190, 0],
    ["short top edge", 100, 100, 190, -600],
    ["short halfway up", 115, 100, 190, -300],
    ["short a third up", 110, 100, 190, -400],
    ["short bottom edge", 190, 100, 190, 600],
    ["short halfway down", 175, 100, 190, 300],
    ["short five sixths down", 185, 100, 190, 500],
    ["short above", 50, 100, 190, -600],
    ["short below", 250, 100, 190, 600],
    ["tiny halfway up", 105, 100, 130, -300],
    ["tiny middle", 115, 100, 130, 0],
    ["tiny halfway down", 125, 100, 130, 300],
    ["empty box", 100, 100, 100, 0],
    ["upside-down box", 100, 120, 100, 0],
  ])("scrolls %s", (_name, y, top, bottom, expected) => {
    expect(scrollSpeed(y, top, bottom)).toBeCloseTo(expected, 5);
  });
});
