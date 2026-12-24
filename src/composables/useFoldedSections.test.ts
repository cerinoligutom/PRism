import { beforeEach, describe, expect, it } from "vitest";

import { useFoldedSections } from "./useFoldedSections";

const STORAGE_KEY = "prism:inbox:folded";

describe("useFoldedSections", () => {
  beforeEach(() => {
    window.localStorage.clear();
  });

  it("starts unfolded and remembers toggles", () => {
    const first = useFoldedSections();
    expect(first.isFolded("needs_reply")).toBe(false);
    first.toggle("needs_reply");
    first.toggle("drafts");
    expect(first.isFolded("needs_reply")).toBe(true);
    expect(first.isFolded("drafts")).toBe(true);
    expect(JSON.parse(window.localStorage.getItem(STORAGE_KEY) ?? "[]")).toEqual([
      "needs_reply",
      "drafts",
    ]);

    const second = useFoldedSections();
    expect(second.isFolded("needs_reply")).toBe(true);
    expect(second.isFolded("drafts")).toBe(true);
    second.toggle("needs_reply");
    expect(second.isFolded("needs_reply")).toBe(false);
    expect(JSON.parse(window.localStorage.getItem(STORAGE_KEY) ?? "[]")).toEqual(["drafts"]);
  });

  it("ignores broken or unknown stored values", () => {
    window.localStorage.setItem(STORAGE_KEY, "{nope");
    expect(useFoldedSections().isFolded("waiting")).toBe(false);

    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(["waiting", "nope", 3]));
    const folded = useFoldedSections();
    expect(folded.isFolded("waiting")).toBe(true);
  });
});
