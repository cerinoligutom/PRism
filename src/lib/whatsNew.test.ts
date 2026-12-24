import { describe, expect, it } from "vitest";

import type { ChangelogEntry } from "./changelog";
import { whatsNewLaunch } from "./whatsNew";

const ENTRY: ChangelogEntry = {
  version: "2.1.0",
  date: "2026-12-24",
  body: "### Added\n\n- Faster sync.",
};

const BASE = {
  accountsLoaded: true,
  settingsLoaded: true,
  hasAccount: true,
  currentVersion: "2.1.0",
  lastSeen: "2.0.0",
  entries: [ENTRY],
};

describe("whatsNewLaunch", () => {
  it("waits until accounts and settings have loaded and there is an account", () => {
    expect(whatsNewLaunch({ ...BASE, accountsLoaded: false }).kind).toBe("wait");
    expect(whatsNewLaunch({ ...BASE, settingsLoaded: false }).kind).toBe("wait");
    expect(whatsNewLaunch({ ...BASE, hasAccount: false }).kind).toBe("wait");
  });

  it("saves the current version without a dialog on a first start", () => {
    expect(whatsNewLaunch({ ...BASE, lastSeen: null })).toEqual({
      kind: "save",
      version: "2.1.0",
    });
  });

  it("saves the current version when there is nothing to show", () => {
    expect(whatsNewLaunch({ ...BASE, entries: [] })).toEqual({
      kind: "save",
      version: "2.1.0",
    });
  });

  it("opens the dialog when there are newer entries", () => {
    expect(whatsNewLaunch(BASE)).toEqual({
      kind: "show",
      version: "2.1.0",
      entries: [ENTRY],
    });
  });
});
