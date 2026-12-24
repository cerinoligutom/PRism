import { beforeEach, describe, expect, it } from "vitest";

import { useFoldedRepositories, useFoldedSections } from "./useFoldedSections";

const STORAGE_KEY = "prism:inbox:folded";
const LISTS_STORAGE_KEY = "prism:lists:folded";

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

  it("reads sections already stored under the inbox entry", () => {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(["drafts", "waiting"]));
    const folded = useFoldedSections();
    expect(folded.isFolded("drafts")).toBe(true);
    expect(folded.isFolded("waiting")).toBe(true);
    expect(folded.isFolded("needs_reply")).toBe(false);
  });

  it("keeps repository names in their own entry and ignores empty ones", () => {
    window.localStorage.setItem(
      LISTS_STORAGE_KEY,
      JSON.stringify(["acme/web", "", 4, "acme/api"]),
    );
    const folded = useFoldedRepositories();
    expect(folded.isFolded("acme/web")).toBe(true);
    expect(folded.isFolded("acme/api")).toBe(true);
    folded.toggle("acme/new");
    expect(JSON.parse(window.localStorage.getItem(LISTS_STORAGE_KEY) ?? "[]")).toEqual([
      "acme/web",
      "acme/api",
      "acme/new",
    ]);
    expect(window.localStorage.getItem(STORAGE_KEY)).toBeNull();
  });

  it("keeps no more than the last 200 repositories", () => {
    const folded = useFoldedRepositories();
    for (let index = 0; index < 205; index += 1) {
      folded.toggle(`acme/repo-${index}`);
    }
    const stored: unknown = JSON.parse(
      window.localStorage.getItem(LISTS_STORAGE_KEY) ?? "[]",
    );
    if (!Array.isArray(stored)) throw new Error("missing stored repositories");
    expect(stored).toHaveLength(200);
    expect(stored[0]).toBe("acme/repo-5");
    expect(stored[199]).toBe("acme/repo-204");
    expect(folded.isFolded("acme/repo-4")).toBe(false);
    expect(folded.isFolded("acme/repo-5")).toBe(true);
  });

  it("ignores broken repository storage", () => {
    window.localStorage.setItem(LISTS_STORAGE_KEY, "{nope");
    expect(useFoldedRepositories().isFolded("acme/web")).toBe(false);
  });
});
