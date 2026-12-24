import { describe, expect, it } from "vitest";

import { keyLabel, type OsName } from "./platform";

describe("keyLabel", () => {
  it.each<[string, OsName, string]>([
    ["Mod+R", "macos", "\u2318R"],
    ["Mod+R", "windows", "Ctrl+R"],
    ["Mod+,", "linux", "Ctrl+,"],
    ["Shift+O", "macos", "Shift+O"],
    ["Shift+O", "windows", "Shift+O"],
    ["Esc", "linux", "Esc"],
  ])("writes %s on %s as %s", (keys, os, label) => {
    expect(keyLabel(keys, os)).toBe(label);
  });
});
