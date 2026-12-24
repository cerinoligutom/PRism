import { describe, expect, it } from "vitest";

import type { CommentDetail, StreamEntry } from "@/api/types";
import { botGroupLabel, groupStreamEntries } from "./pullRequestStream";

function entry(
  id: string,
  login: string,
  isBot: boolean,
  at: number,
): StreamEntry {
  const comment: CommentDetail = {
    id,
    url: `https://github.com/acme/web/pull/1#discussion_r_${id}`,
    author: {
      login,
      avatar_url: null,
      is_bot: isBot,
    },
    at,
    html: `<p>${id} body</p>`,
    is_new: false,
  };
  return { kind: "comment", review: null, comment };
}

describe("botGroupLabel", () => {
  it.each([
    [2, ["adas-bot"], "2 comments by adas-bot"],
    [3, ["adas-bot", "lint-bot"], "3 comments by adas-bot and lint-bot"],
    [7, ["a", "b", "c", "d"], "7 comments by a, b and 2 more"],
    [5, ["a", "b", "c"], "5 comments by a, b and 1 more"],
  ])("formats %i comments by %j", (count, names, expected) => {
    expect(botGroupLabel(count, names)).toBe(expected);
  });
});

describe("groupStreamEntries", () => {
  it("folds a run of bot comments between people", () => {
    const stream = [
      entry("a", "ada", false, 10),
      entry("b1", "lint-bot", true, 11),
      entry("b2", "lint-bot", true, 12),
      entry("b3", "review-bot", true, 13),
      entry("z", "chi", false, 14),
    ];
    const rows = groupStreamEntries(stream, new Set());
    expect(rows.map((row) => row.kind)).toEqual([
      "entry",
      "bot-group",
      "entry",
    ]);
    const group = rows[1];
    expect(group?.kind).toBe("bot-group");
    if (group?.kind !== "bot-group") return;
    expect(group.entries.map((item) => item.comment.id)).toEqual(["b1", "b2", "b3"]);
    expect(group.label).toBe("3 comments by lint-bot and review-bot");
    expect(group.at).toBe(13);
  });

  it("keeps a single bot comment as its own row", () => {
    const rows = groupStreamEntries(
      [entry("a", "ada", false, 10), entry("b", "lint-bot", true, 11)],
      new Set(),
    );
    expect(rows.map((row) => row.kind)).toEqual(["entry", "entry"]);
    expect(rows[1]?.kind === "entry" && rows[1].entry.comment.id).toBe("b");
  });

  it("never folds a comment that is new, and it breaks the run", () => {
    const stream = [
      entry("b1", "lint-bot", true, 10),
      entry("b2", "lint-bot", true, 11),
      entry("b3", "lint-bot", true, 12),
      entry("b4", "lint-bot", true, 13),
    ];
    const rows = groupStreamEntries(stream, new Set(["b2"]));
    expect(rows.map((row) => (row.kind === "entry" ? row.entry.comment.id : row.label))).toEqual([
      "b1",
      "b2",
      "2 comments by lint-bot",
    ]);
    expect(rows[1]?.kind).toBe("entry");
  });
});
