import { describe, expect, it } from "vitest";
import type { ChangeVersion } from "../../data/changes.data";
import { shownVersions } from "./changes";

function entry(version: string, date = ""): ChangeVersion {
  return { version, date, dateLabel: date, html: `<p>${version}</p>` };
}

const ALPHA = { version: "2.0.0-alpha.8", prerelease: true };
const FINISHED = { version: "2.0.0", prerelease: false };

function headings(versions: readonly ChangeVersion[], newest: typeof ALPHA): string[] {
  return shownVersions(versions, newest).map(({ heading }) => heading);
}

describe("shownVersions", () => {
  it.each([
    ["a pre-release has what's unreleased", [entry("Unreleased")], ALPHA, ["2.0.0, so far"]],
    ["a version waits for its release", [entry("2.0.0", "2027-01-05")], ALPHA, ["2.0.0, so far"]],
    [
      "what came after a version that waits isn't in the pre-release",
      [entry("Unreleased"), entry("2.0.0", "2027-01-05"), entry("1.0.0", "2026-01-01")],
      ALPHA,
      ["2.0.0, so far", "1.0.0"],
    ],
    [
      "nobody has what's unreleased after a finished version",
      [entry("Unreleased"), entry("2.0.0", "2027-01-05")],
      FINISHED,
      ["2.0.0"],
    ],
    [
      "nobody has the version after the finished one yet",
      [entry("2.0.1", "2027-02-01"), entry("2.0.0", "2027-01-05")],
      FINISHED,
      ["2.0.0"],
    ],
    ["there may be nothing to list", [], ALPHA, []],
  ])("%s", (_name, versions, newest, expected) => {
    expect(headings(versions, newest)).toEqual(expected);
  });

  it("says which pre-release to try, and gives no date before the release", () => {
    const [first] = shownVersions([entry("2.0.0", "2027-01-05")], ALPHA);
    expect(first).toMatchObject({
      date: "",
      note: "2.0.0 isn't finished yet, but you can try the pre-release 2.0.0-alpha.8.",
      html: "<p>2.0.0</p>",
    });
  });
});
