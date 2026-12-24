import { describe, expect, it } from "vitest";

import { pullRequestStats } from "@/lib/pullRequestStats";
import { sampleRow, sampleStats } from "@/lib/guideSample";
import { statIcon } from "./paneStatIcons";

describe("paneStatIcons", () => {
  it("has an icon for every stat and each state of age", () => {
    const row = sampleRow(1_000_000);
    const groups = pullRequestStats(row, sampleStats(1_000_000), 1_000_000);
    for (const stat of [...groups.times, ...groups.counts]) {
      expect(statIcon(stat, "open")).toBeDefined();
    }
    const age = groups.times.find((stat) => stat.id === "age");
    if (age === undefined) throw new Error("missing age stat");
    expect(statIcon(age, "open")).not.toBe(statIcon(age, "merged"));
    expect(statIcon(age, "merged")).not.toBe(statIcon(age, "closed"));
    const comments = groups.counts.find((stat) => stat.id === "comments");
    if (comments === undefined) throw new Error("missing comments stat");
    expect(statIcon(comments, "open")).toBe(statIcon(comments, "merged"));
  });
});
