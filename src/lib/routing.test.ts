import { describe, expect, it, vi } from "vitest";

import {
  copyQueryExcept,
  hasPane,
  ignoreAddressLimit,
  queryText,
  welcomeRedirect,
} from "./routing";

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

describe("ignoreAddressLimit", () => {
  function historyWith(change: () => void): History {
    const history = { pushState: vi.fn(change), replaceState: vi.fn(change) };
    return history as unknown as History;
  }

  it("still changes the address", () => {
    const history = historyWith(() => undefined);
    const { pushState, replaceState } = history;
    ignoreAddressLimit(history);
    history.pushState({ a: 1 }, "", "/a");
    history.replaceState({ b: 2 }, "", "/b");
    expect(pushState).toHaveBeenCalledExactlyOnceWith({ a: 1 }, "", "/a");
    expect(replaceState).toHaveBeenCalledExactlyOnceWith({ b: 2 }, "", "/b");
  });

  it("hides that the browser refused a change, but no other problem", () => {
    const limited = historyWith(() => {
      throw new DOMException("Too many", "SecurityError");
    });
    ignoreAddressLimit(limited);
    expect(() => limited.replaceState({}, "", "/a")).not.toThrow();

    const broken = historyWith(() => {
      throw new DOMException("Can't be cloned", "DataCloneError");
    });
    ignoreAddressLimit(broken);
    expect(() => broken.replaceState({}, "", "/a")).toThrow("Can't be cloned");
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

describe("hasPane", () => {
  it.each([
    ["/", true],
    ["/activity", true],
    ["/list/authored", true],
    ["/view/3", true],
    ["/archive", true],
    ["/settings/inbox", false],
    ["/guide", false],
    ["/welcome", false],
  ])("%s: %s", (path, expected) => {
    expect(hasPane(path)).toBe(expected);
  });
});
