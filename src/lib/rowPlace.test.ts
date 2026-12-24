import { describe, expect, it } from "vitest";

import type { Row } from "@/api/types";
import { makeTestRow } from "@/lib/testFixtures";
import { placeOf, putBack } from "./rowPlace";

function rows(ids: string): Row[] {
  return Array.from(ids, (id) => makeTestRow({ key: { account_id: 1, id } }));
}

function ids(list: readonly Row[]): string {
  return list.map((row) => row.key.id).join("");
}

describe("putBack", () => {
  it.each([
    ["nothing changed", "abXcd", "abXcd", "abXcd"],
    ["it moved to the top", "abXcd", "Xabcd", "abXcd"],
    ["it moved to the end", "abXcd", "abcdX", "abXcd"],
    ["it left the list", "abXcd", "abcd", "abXcd"],
    ["a row above it left", "abXcd", "bXcd", "bXcd"],
    ["the row right above it left", "abXcd", "aXcd", "aXcd"],
    ["every row above it left", "abXcd", "cXd", "Xcd"],
    ["the row right below it left", "abXcd", "abdX", "abXd"],
    ["a row came in at the top", "abXcd", "nabcXd", "nabXcd"],
    ["a row came in at the top and it was first", "Xab", "nabX", "nXab"],
    ["a row came in at the top and it left", "aXb", "nab", "naXb"],
    ["a row above it moved to the top", "naXc", "anXc", "anXc"],
    ["a row below it moved to the top", "aXc", "caX", "caX"],
    ["it was last", "abX", "Xab", "abX"],
    ["none of the others is left", "aXb", "mXn", "mXn"],
    ["it's the only one", "X", "", "X"],
  ])("when %s", (_name, before, now, expected) => {
    const earlier = rows(before);
    const index = before.indexOf("X");
    const row = earlier[index];
    if (row === undefined) throw new Error("missing X");
    expect(ids(putBack(rows(now), row, placeOf(earlier, index)))).toBe(expected);
  });
});
