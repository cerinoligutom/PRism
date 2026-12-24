import { describe, expect, it } from "vitest";

import { makeTestRow } from "@/lib/testFixtures";
import { pullRequestName, pullRequestsText } from "./names";

const FIRST = { account_id: 1, id: "PR_1" };
const SECOND = { account_id: 1, id: "PR_2" };
const ROW = makeTestRow({ key: FIRST, owner: "acme", repo: "web", number: 482 });

describe("pull request names", () => {
  it("names one the way GitHub does", () => {
    expect(pullRequestName(ROW)).toBe("acme/web #482");
  });

  it.each([
    ["the name of a single one", [FIRST], "acme/web #482"],
    ["the number of several", [FIRST, SECOND], "2 pull requests"],
    ["no name when the row is gone", [SECOND], "the pull request"],
  ])("gives %s", (_, keys, expected) => {
    expect(pullRequestsText(keys, [ROW])).toBe(expected);
  });
});
