import { describe, expect, it } from "vitest";

import { copyQueryExcept, queryText, welcomeRedirect } from "./routing";

describe("welcomeRedirect", () => {
  it("waits until accounts have loaded", () => {
    expect(
      welcomeRedirect("/", { loaded: false, accountCount: 0 }),
    ).toBeNull();
    expect(
      welcomeRedirect("/settings/inbox", { loaded: false, accountCount: 2 }),
    ).toBeNull();
  });

  it("sends every address to welcome without an account", () => {
    for (const path of ["/", "/activity", "/settings/inbox", "/list/authored"]) {
      expect(welcomeRedirect(path, { loaded: true, accountCount: 0 })).toBe(
        "/welcome",
      );
    }
    expect(
      welcomeRedirect("/welcome", { loaded: true, accountCount: 0 }),
    ).toBeNull();
  });

  it("sends welcome to the inbox once there is an account", () => {
    expect(
      welcomeRedirect("/welcome", { loaded: true, accountCount: 1 }),
    ).toBe("/");
    expect(
      welcomeRedirect("/settings/accounts", { loaded: true, accountCount: 1 }),
    ).toBeNull();
  });
});

describe("route query helpers", () => {
  it("reads a single value and ignores malformed entries", () => {
    expect(queryText("abc")).toBe("abc");
    expect(queryText(["first", "second"])).toBe("first");
    expect(queryText(undefined)).toBeNull();
    expect(queryText([1, "two"])).toBeNull();
    expect(queryText(null)).toBeNull();
  });

  it("copies a query without the named values", () => {
    expect(
      copyQueryExcept(
        { q: "x", sort: "newest", foo: "bar", list: ["a", 2, "b"] },
        ["q", "sort"],
      ),
    ).toEqual({ foo: "bar", list: ["a", "b"] });
  });
});
