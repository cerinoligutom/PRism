import { describe, expect, it } from "vitest";

import type { AppInfo } from "@/api/types";
import { appInfoCopyLine, appInfoLine, builtDateText } from "./appInfo";
import { detectOs, notificationOptionText, osDisplayName } from "./platform";

const INFO: AppInfo = {
  version: "2.0.0",
  commit: "8f2c1d9",
  built_at: "2026-12-24T09:00:00Z",
  os: "macos",
  arch: "arm64",
};

describe("about text", () => {
  it("shows the version, commit, date and system", () => {
    expect(builtDateText(INFO.built_at)).toBe("24 December 2026");
    expect(appInfoLine(INFO)).toBe(
      "Built from 8f2c1d9 on 24 December 2026, for macOS on arm64",
    );
    expect(appInfoLine({ ...INFO, built_at: "unknown" })).toContain(
      "an unknown date",
    );
  });

  it("copies version, commit, date, system and architecture on one line", () => {
    const line = appInfoCopyLine(INFO);
    expect(line).toContain("2.0.0");
    expect(line).toContain("8f2c1d9");
    expect(line).toContain("24 December 2026");
    expect(line).toContain("macOS");
    expect(line).toContain("arm64");
    expect(line).not.toContain("\n");
  });

  it("names the system and where notifications are allowed", () => {
    expect(detectOs("MacIntel", "")).toBe("macos");
    expect(detectOs("Win32", "")).toBe("windows");
    expect(detectOs("Linux x86_64", "")).toBe("linux");
    expect(osDisplayName("windows")).toBe("Windows");
    expect(notificationOptionText("macos")).toContain(
      "System Settings, under Notifications",
    );
    expect(notificationOptionText("windows")).toContain(
      "Windows settings, under System and Notifications",
    );
    expect(notificationOptionText("linux")).toContain(
      "the settings of your desktop",
    );
  });
});
