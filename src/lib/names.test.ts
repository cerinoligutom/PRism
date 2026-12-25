import { describe, expect, it } from "vitest";

import { makeTestPerson, makeTestRow } from "@/lib/testFixtures";
import { authorName, pullRequestName, pullRequestsText } from "./names";

const FIRST = { account_id: 1, id: "PR_1" };
const SECOND = { account_id: 1, id: "PR_2" };
const ROW = makeTestRow({ key: FIRST, owner: "acme", repo: "web", number: 482 });

describe("the author's name", () => {
  it.each([
    ["you for your own", { author: makeTestPerson("ada"), is_yours: true }, "you"],
    ["the login of someone else", { author: makeTestPerson("ada"), is_yours: false }, "ada"],
    ["the bot whose work is assigned to you", { author: makeTestPerson("renovate", true), is_yours: true }, "renovate"],
    ["that the account is gone", { author: null, is_yours: false }, "A deleted account"],
  ])("says %s", (_, row, expected) => {
    expect(authorName(row)).toBe(expected);
  });
});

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
