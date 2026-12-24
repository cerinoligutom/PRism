import { describe, expect, it } from "vitest";

import { welcomeRedirect } from "./routing";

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
