import { describe, expect, it } from "vitest";

import type { SyncStatus } from "@/api/types";
import {
  accountStatusText,
  allowancePercent,
  allowanceText,
  formatCountdown,
  isLowAllowance,
  syncedAgoLabel,
  syncProblemSentence,
  unreadableSentence,
} from "./syncText";

function status(overrides: Partial<SyncStatus> = {}): SyncStatus {
  return {
    account_id: 1,
    phase: "waiting",
    last_synced_at: 1_000,
    next_sync_at: 1_060,
    progress: null,
    problem: null,
    unreadable: [],
    budget: null,
    ...overrides,
  };
}

describe("sync problem sentences", () => {
  it("matches the banner words", () => {
    expect(syncProblemSentence("signed_out", { logins: ["ada"] })).toBe(
      "GitHub doesn't accept ada's sign-in any more.",
    );
    expect(syncProblemSentence("signed_out", { logins: ["ada", "ben"] })).toBe(
      "GitHub doesn't accept the sign-ins of ada and ben any more.",
    );
    expect(
      syncProblemSentence("signed_out", { logins: ["ada", "ben", "chi"] }),
    ).toBe("GitHub doesn't accept the sign-ins of ada, ben and chi any more.");
    expect(syncProblemSentence("signed_out", { logins: [] })).toBe(
      "GitHub doesn't accept your sign-in any more.",
    );
    expect(syncProblemSentence("signed_out")).toBe(
      "GitHub doesn't accept your sign-in any more.",
    );
    expect(syncProblemSentence("offline")).toBe(
      "You're offline. PRism will try again soon.",
    );
    const at = new Date(2026, 0, 1, 14, 5, 0).getTime() / 1000;
    expect(syncProblemSentence("offline", { lastSyncedAt: at })).toBe(
      "You're offline. This is how it was at 14:05.",
    );
    expect(syncProblemSentence("outage")).toBe(
      "GitHub has a problem. PRism will try again soon.",
    );
    expect(syncProblemSentence("rate_limited")).toBe(
      "GitHub is limiting requests. PRism will try again soon.",
    );
    expect(syncProblemSentence("rate_limited", { resetsAt: at })).toBe(
      "GitHub is limiting requests. PRism will continue at 14:05.",
    );
    expect(syncProblemSentence("unexpected")).toBe(
      "Something went wrong while syncing. PRism will try again soon.",
    );
    expect(unreadableSentence(["acme/secret#12", "acme/secret#40"])).toBe(
      "GitHub won't let PRism read acme/secret #12 and acme/secret #40.",
    );
  });

  it.each([
    ["macos", "the macOS keychain"],
    ["windows", "Windows Credential Manager"],
    ["linux", "your desktop's keyring"],
  ] as const)("names the sign-in store on %s", (os, name) => {
    const sentence = syncProblemSentence("keychain", { os });
    expect(sentence).toBe(
      `PRism can't read its saved sign-ins from ${name}. Unlock it and PRism will try again.`,
    );
    if (os !== "macos") expect(sentence).not.toContain("keychain");
  });
});

describe("sync status text", () => {
  it("formats synced age and countdown", () => {
    expect(syncedAgoLabel(980, 1_000)).toBe("Synced 20s ago");
    expect(syncedAgoLabel(1_000, 1_000)).toBe("Synced now");
    expect(formatCountdown(40)).toBe("40s");
    expect(formatCountdown(80)).toBe("1m 20s");
    expect(formatCountdown(3_600)).toBe("1h 0m");
  });

  it("gives the words for each account state", () => {
    expect(accountStatusText(status(), "ada", 1_020)).toBe(
      "Synced 20s ago, again in 40s",
    );
    expect(
      accountStatusText(status({ phase: "syncing", progress: { done: 40, total: 120 } }), "ada", 1_020),
    ).toBe("Loading 40 of 120");
    expect(accountStatusText(status({ phase: "syncing" }), "ada", 1_020)).toBe(
      "Syncing",
    );
    expect(
      accountStatusText(status({ problem: "signed_out" }), "ada", 1_020),
    ).toBe("GitHub doesn't accept ada's sign-in any more.");
    expect(accountStatusText(status({ last_synced_at: null }), "ada", 1_020)).toBe(
      "Not synced yet",
    );
    expect(accountStatusText(null, "ada", 1_020)).toBe("Not synced yet");
  });

  it("describes the allowance and marks under 10% as low", () => {
    const budget = { limit: 5000, remaining: 4702, resets_at: 1_000 };
    expect(allowancePercent(budget)).toBeCloseTo(94.04, 1);
    expect(isLowAllowance(budget)).toBe(false);
    expect(isLowAllowance({ limit: 5000, remaining: 499, resets_at: 1_000 })).toBe(
      true,
    );
    const at = new Date(2026, 0, 1, 14, 20, 0).getTime() / 1000;
    expect(
      allowanceText({ limit: 5000, remaining: 4702, resets_at: at }),
    ).toBe("4,702 of the 5,000 points GitHub allows an hour are left, until 14:20");
  });
});
