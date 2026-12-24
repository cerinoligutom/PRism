import { CircleAlert, Clock, CloudOff, EyeOff, ShieldAlert, WifiOff } from "@lucide/vue";
import { describe, expect, it } from "vitest";

import type { SyncProblem } from "@/api/types";
import { SYNC_PROBLEMS } from "./syncProblems";

const PROBLEMS: readonly SyncProblem[] = [
  "offline",
  "signed_out",
  "rate_limited",
  "outage",
  "keychain",
  "unexpected",
];

describe("sync problems", () => {
  it.each(PROBLEMS)("has an entry for %s", (problem) => {
    const entry = SYNC_PROBLEMS[problem];
    expect(entry).toBeDefined();
    expect(entry.word).toEqual(expect.any(String));
    expect(["info", "warning", "danger"]).toContain(entry.tone);
  });

  it.each([
    ["offline", WifiOff, "warning", "Offline"],
    ["outage", CloudOff, "warning", "GitHub has a problem"],
    ["rate_limited", Clock, "warning", "Limited by GitHub"],
    ["signed_out", ShieldAlert, "danger", "Signed out"],
    ["keychain", ShieldAlert, "danger", "Can't read the sign-in"],
    ["unexpected", CircleAlert, "danger", "Sync failed"],
  ] as const)("gives %s its icon, tone and words", (problem, icon, tone, word) => {
    expect(SYNC_PROBLEMS[problem]).toEqual({ icon, tone, word });
  });

  it("has an entry for an unreadable pull request with no sync-line words", () => {
    expect(SYNC_PROBLEMS.unreadable).toEqual({
      icon: EyeOff,
      tone: "info",
      word: null,
    });
  });
});
