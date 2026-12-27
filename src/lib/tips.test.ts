import { describe, expect, it } from "vitest";

import type { AskKind, CheckOutcome, ThreadDetail } from "@/api/types";
import { ASK_ICONS } from "./askIcons";
import { DAY, formatExactTime, HOUR } from "./format";
import { GUIDE_STANDING_ORDER, GUIDE_STATE_ORDER } from "./guide";
import { sampleStandingRow } from "./guideSample";
import { standing } from "./signals";
import { makeTestPerson, makeTestReviewerState, makeTestRow } from "./testFixtures";
import {
  askTip,
  checkTip,
  newCountTip,
  standingTip,
  stateTip,
  threadTip,
} from "./tips";

const NOW = 1_000_000;

function thread(overrides: Partial<ThreadDetail>): ThreadDetail {
  return { state: "open", resolved_by: null, ...overrides } as ThreadDetail;
}

describe("askTip", () => {
  it.each<[AskKind, "new" | "seen" | "over", string, string]>([
    ["mention", "new", "Someone mentioned you.", "Filled, because it's new."],
    ["reply", "seen", "Someone replied in a thread you're in.", "Outlined, because you've seen it."],
    ["team_review", "over", "One of your teams was asked to review.", "Grey, because it no longer needs you."],
  ])("says what %s means and why it looks %s", (kind, look, text, note) => {
    expect(askTip(kind, look)).toEqual({ text, note });
  });

  it("has a plain sentence for every kind", () => {
    for (const kind of Object.keys(ASK_ICONS) as AskKind[]) {
      const { text } = askTip(kind, "new");
      expect(text).toMatch(/^[A-Z].*\.$/);
      expect(text).not.toContain("**");
    }
  });
});

describe("stateTip", () => {
  it("has the state's name and its explanation", () => {
    expect(stateTip("draft")).toEqual({ title: "Draft", text: "The author is still working on it." });
  });

  it("explains every state", () => {
    for (const kind of GUIDE_STATE_ORDER) expect(stateTip(kind).text).toMatch(/^[A-Z].*\.$/);
  });

  it("doesn't call an open one what its label below may deny", () => {
    const { text } = stateTip("open");
    expect(text).not.toMatch(/ready|review|approved|changes|conflicts/i);
  });
});

describe("standingTip", () => {
  it("has the label as a sentence, what it means and the exact time", () => {
    const row = makeTestRow({ status: "changes_requested", status_since: NOW - 4 * HOUR });
    expect(standingTip(standing(row, NOW))).toEqual({
      title: "Changes requested for 4h",
      text: "A reviewer wants changes first.",
      note: formatExactTime(NOW - 4 * HOUR),
    });
  });

  it("says what a review still needs, also when someone has approved", () => {
    const row = makeTestRow({
      status: "in_review",
      status_since: NOW - DAY,
      reviewers: [makeTestReviewerState("ben", "approved"), makeTestReviewerState("chi", "pending")],
    });
    expect(standingTip(standing(row, NOW))).toMatchObject({
      title: "In review for 1d",
      text: "Someone has reviewed it, but an approval is still missing.",
    });
  });

  it("leaves it at the sentence for an approved one, which has what's still missing", () => {
    const row = makeTestRow({
      status: "approved",
      status_since: NOW - 2 * DAY,
      checks: { state: "running", total: 14, passed: 8, failed: 0, running: 6 },
    });
    expect(standingTip(standing(row, NOW))).toEqual({
      text: "Approved for 2d, but the checks are still running",
      note: formatExactTime(NOW - 2 * DAY),
    });
  });

  it("has no time when it isn't known", () => {
    const row = makeTestRow({ status: "in_review", has_conflicts: true, base_branch: "main" });
    expect(standingTip(standing(row, NOW))).toEqual({
      title: "Conflicts with main",
      text: "It can't be merged until its conflicts are resolved.",
      note: undefined,
    });
  });

  it("explains every label except Approved", () => {
    for (const kind of GUIDE_STANDING_ORDER) {
      const tip = standingTip(standing(sampleStandingRow(kind, NOW), NOW));
      if (kind === "approved") expect(tip.title).toBeUndefined();
      else expect(tip.text).toMatch(/^[A-Z].*\.$/);
    }
  });
});

describe("threadTip", () => {
  it.each<[string, Partial<ThreadDetail>, string]>([
    ["an open one", { state: "open" }, "Open: it waits for someone else."],
    ["one that needs you", { state: "needs_you" }, "Needs you: it waits for your answer."],
    ["a resolved one", { state: "resolved", resolved_by: makeTestPerson("ada") }, "Resolved by ada"],
    ["one resolved by an unknown person", { state: "resolved" }, "Resolved"],
  ])("says where %s stands", (_name, overrides, expected) => {
    expect(threadTip(thread(overrides)).text).toBe(expected);
  });
});

describe("checkTip", () => {
  it("tells outcomes apart that share an icon", () => {
    const crosses: CheckOutcome[] = ["failed", "action_required", "cancelled"];
    const rings: CheckOutcome[] = ["running", "queued"];
    const dashes: CheckOutcome[] = ["neutral", "skipped"];
    for (const group of [crosses, rings, dashes]) {
      expect(new Set(group.map((outcome) => checkTip(outcome).text)).size).toBe(group.length);
    }
  });
});

describe("newCountTip", () => {
  it.each([
    [1, "1 pull request has something new"],
    [1204, "1,204 pull requests have something new"],
  ])("says what %i counts", (count, expected) => {
    expect(newCountTip(count).text).toBe(expected);
  });
});
