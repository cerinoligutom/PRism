import { CircleCheck, Eye, GitMerge, Hourglass, Reply, Timer } from "@lucide/vue";
import { describe, expect, it } from "vitest";

import { WORK_STAT_IDS } from "@/lib/workStats";
import { WORK_STAT_ICONS } from "./workStatIcons";

describe("WORK_STAT_ICONS", () => {
  it("gives every work stat its icon in order", () => {
    expect(Object.keys(WORK_STAT_ICONS)).toEqual([...WORK_STAT_IDS]);
    expect(WORK_STAT_IDS.map((id) => WORK_STAT_ICONS[id])).toEqual([
      GitMerge,
      Eye,
      CircleCheck,
      Timer,
      Hourglass,
      Reply,
    ]);
  });
});
