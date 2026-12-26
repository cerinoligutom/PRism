import { describe, expect, it } from "vitest";

import type { AtLogin } from "@/api/types";
import {
  atLoginOptionText,
  keyLabel,
  trayIconOptionName,
  trayIconOptionText,
  type OsName,
} from "./platform";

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

describe("trayIconOptionName", () => {
  it.each<[OsName, string]>([
    ["macos", "Icon in the menu bar"],
    ["windows", "Icon next to the clock"],
    ["linux", "Icon in the top bar or panel"],
  ])("names the icon on %s", (os, name) => {
    expect(trayIconOptionName(os)).toBe(name);
  });
});

describe("trayIconOptionText", () => {
  const base = "Says how many pull requests have something new, and lists them";

  it("explains the icon without mentioning closing on macOS", () => {
    expect(trayIconOptionText("macos")).toBe(base);
  });

  it("explains that closing quits without the icon on Windows", () => {
    expect(trayIconOptionText("windows")).toBe(
      `${base}. Without it, PRism quits when you close its window.`,
    );
  });

  it("adds the desktop extension note on Linux", () => {
    expect(trayIconOptionText("linux")).toBe(
      `${base}. Without it, PRism quits when you close its window. GNOME only shows it with an extension such as AppIndicator.`,
    );
  });
});

describe("atLoginOptionText", () => {
  const background = "In the background, without its window";
  const withWindow = "With its window, because its icon is turned off";
  const blocked =
    "macOS doesn't allow it yet. Turn on PRism in System Settings, under General and Login Items.";

  it.each<[AtLogin, boolean, string]>([
    ["off", true, background],
    ["on", true, background],
    ["off", false, background],
    ["on", false, background],
    ["blocked", true, blocked],
    ["blocked", false, blocked],
  ])(
    "explains macOS with the login state %s and the icon %s",
    (state, trayIcon, text) => {
      expect(atLoginOptionText("macos", state, trayIcon)).toBe(text);
    },
  );

  it.each<OsName>(["windows", "linux"])(
    "says PRism opens with its window on %s while the icon is off",
    (os) => {
      expect(atLoginOptionText(os, "off", false)).toBe(withWindow);
      expect(atLoginOptionText(os, "on", false)).toBe(withWindow);
      expect(atLoginOptionText(os, "off", true)).toBe(background);
      expect(atLoginOptionText(os, "on", true)).toBe(background);
    },
  );
});
