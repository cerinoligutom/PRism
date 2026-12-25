import { describe, expect, it } from "vitest";

import { compareVersions } from "./semver";

describe("compareVersions", () => {
  it.each([
    ["2.0.0-alpha.1", "2.0.0-alpha.2"],
    ["2.0.0-alpha.2", "2.0.0-alpha.10"],
    ["2.0.0-alpha.10", "2.0.0-beta.1"],
    ["2.0.0-beta.1", "2.0.0"],
    ["2.0.0", "2.0.1-alpha.1"],
    ["2.0.9", "2.0.10"],
    ["2.9.0", "2.10.0"],
    ["9.0.0", "10.0.0"],
  ])("puts %s before %s", (older, newer) => {
    expect(compareVersions(older, newer)).toBeLessThan(0);
    expect(compareVersions(newer, older)).toBeGreaterThan(0);
  });

  it.each([
    ["2.0.0", "2.0.0"],
    ["2.0.0-alpha.1", "2.0.0-alpha.1"],
    ["2.0.0+one", "2.0.0+two"],
  ])("takes %s and %s for the same", (one, other) => {
    expect(compareVersions(one, other)).toBe(0);
  });
});
