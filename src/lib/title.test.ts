import { describe, expect, it } from "vitest";

import { plainTitle, titleParts, type TitlePart } from "./title";

const plain = (text: string): TitlePart => ({ text, code: false });
const code = (text: string): TitlePart => ({ text, code: true });

const CASES: ReadonlyArray<{
  readonly name: string;
  readonly title: string;
  readonly expected: readonly TitlePart[];
}> = [
  { name: "no code", title: "Fix the cache", expected: [plain("Fix the cache")] },
  {
    name: "one code span",
    title: "Fix `parseConfig` for empty files",
    expected: [plain("Fix "), code("parseConfig"), plain(" for empty files")],
  },
  {
    name: "two code spans",
    title: "Fix `parseConfig` and `loadConfig`",
    expected: [plain("Fix "), code("parseConfig"), plain(" and "), code("loadConfig")],
  },
  {
    name: "code at the start",
    title: "`parseConfig` fails on empty files",
    expected: [code("parseConfig"), plain(" fails on empty files")],
  },
  {
    name: "code at the end",
    title: "Fix `parseConfig`",
    expected: [plain("Fix "), code("parseConfig")],
  },
  { name: "lone backtick", title: "Fix `parseConfig", expected: [plain("Fix `parseConfig")] },
  {
    name: "double backticks around a single backtick",
    title: "Use `` ` `` here",
    expected: [plain("Use "), code("`"), plain(" here")],
  },
  { name: "spaces at both ends", title: "` parseConfig `", expected: [code("parseConfig")] },
  { name: "only spaces", title: "`   `", expected: [code("   ")] },
  { name: "only spaces without code", title: "   ", expected: [plain("   ")] },
  { name: "empty title", title: "", expected: [] },
  {
    name: "neighbouring plain text stays one part",
    title: "Use `` and ` here",
    expected: [plain("Use `` and ` here")],
  },
  {
    name: "a longer run inside a code span stays text",
    title: "`a``b`",
    expected: [code("a``b")],
  },
  {
    name: "code directly next to text",
    title: "a`b`c",
    expected: [plain("a"), code("b"), plain("c")],
  },
];

describe("titleParts", () => {
  it.each(CASES)("$name", ({ title, expected }) => {
    expect(titleParts(title)).toEqual(expected);
  });
});

describe("plainTitle", () => {
  it("removes the backticks that mark code", () => {
    expect(plainTitle("Fix `parseConfig` for empty files")).toBe(
      "Fix parseConfig for empty files",
    );
  });

  it("keeps a backtick without a partner", () => {
    expect(plainTitle("Fix `parseConfig")).toBe("Fix `parseConfig");
  });

  it("takes one space off a code span with spaces at both ends", () => {
    expect(plainTitle("Fix ` parseConfig `")).toBe("Fix parseConfig");
  });

  it("returns an empty string for an empty title", () => {
    expect(plainTitle("")).toBe("");
  });
});
