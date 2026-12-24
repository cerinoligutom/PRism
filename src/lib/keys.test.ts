import { describe, expect, it } from "vitest";

import { keyFromText, keyText, sameKey } from "./keys";

describe("keys", () => {
  const key = { account_id: 2, id: "PR_kwDO_abc" };

  it("compares keys by account and id", () => {
    expect(sameKey(key, { account_id: 2, id: "PR_kwDO_abc" })).toBe(true);
    expect(sameKey(key, { account_id: 1, id: "PR_kwDO_abc" })).toBe(false);
    expect(sameKey(key, { account_id: 2, id: "PR_other" })).toBe(false);
  });

  it("round-trips through keyText and keyFromText", () => {
    expect(keyText(key)).toBe("2:PR_kwDO_abc");
    expect(keyFromText(keyText(key))).toEqual(key);
    expect(keyFromText("2:PR:with:colons")).toEqual({
      account_id: 2,
      id: "PR:with:colons",
    });
  });

  it.each(["", "abc", "1:", ":PR_1", "0:PR_1", "-1:PR_1", "x:PR_1"])(
    "rejects malformed key text %s",
    (value) => {
      expect(keyFromText(value)).toBeNull();
    },
  );
});
