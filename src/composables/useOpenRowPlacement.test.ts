import { computed, nextTick, ref } from "vue";
import { describe, expect, it } from "vitest";

import type { Row } from "@/api/types";
import type { OpenPullRequestState } from "@/composables/useOpenPullRequest";
import { sameKey } from "@/lib/keys";
import { makeTestRow } from "@/lib/testFixtures";
import { useOpenRowPlacement, type OpenRowPin } from "./useOpenRowPlacement";

const KEY_A = { account_id: 1, id: "a" };
const KEY_B = { account_id: 1, id: "b" };

function row(id: string, title: string): Row {
  return makeTestRow({ key: { account_id: 1, id }, title });
}

describe("useOpenRowPlacement", () => {
  it("keeps the open row at its place across data changes and uses live data", async () => {
    const active = ref<OpenPullRequestState | null>({ key: KEY_A, ask: null });
    const context = ref("initial");
    const source = ref<Row[]>([row("a", "A"), row("b", "B"), row("c", "C")]);
    const live = ref<Row[]>([row("a", "A"), row("b", "B"), row("c", "C")]);

    const placement = useOpenRowPlacement<Row[], number>({
      current: active,
      contextKey: computed(() => context.value),
      source: computed(() => source.value),
      locate: (rows, key) => {
        const index = rows.findIndex((item) => sameKey(item.key, key));
        const found = rows[index];
        return index < 0 || found === undefined ? null : { row: found, location: index };
      },
      findLive: (key) => live.value.find((item) => sameKey(item.key, key)) ?? null,
      apply: (rows, pin: OpenRowPin<number> | null, liveRow: Row | null) => {
        if (pin === null) return rows.slice();
        const rest = rows.filter((item) => !sameKey(item.key, pin.key));
        rest.splice(Math.min(pin.location, rest.length), 0, liveRow ?? pin.row);
        return rest;
      },
    });

    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["a", "b", "c"]);

    live.value = [row("a", "A live"), row("b", "B"), row("c", "C")];
    source.value = [row("b", "B"), row("c", "C")];
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["a", "b", "c"]);
    expect(placement.displayed.value[0]?.title).toBe("A live");

    live.value = [row("b", "B"), row("c", "C")];
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["a", "b", "c"]);
    expect(placement.displayed.value[0]?.title).toBe("A");
    expect(placement.pin.value?.row.title).toBe("A");
  });

  it("works the list out anew when the context changes", async () => {
    const active = ref<OpenPullRequestState | null>({ key: KEY_B, ask: null });
    const context = ref("one");
    const source = ref<Row[]>([row("a", "A"), row("b", "B"), row("c", "C")]);

    const placement = useOpenRowPlacement<Row[], number>({
      current: active,
      contextKey: computed(() => context.value),
      source: computed(() => source.value),
      locate: (rows, key) => {
        const index = rows.findIndex((item) => sameKey(item.key, key));
        const found = rows[index];
        return index < 0 || found === undefined ? null : { row: found, location: index };
      },
      findLive: (key) => source.value.find((item) => sameKey(item.key, key)) ?? null,
      apply: (rows, pin: OpenRowPin<number> | null, liveRow: Row | null) => {
        if (pin === null) return rows.slice();
        const rest = rows.filter((item) => !sameKey(item.key, pin.key));
        rest.splice(Math.min(pin.location, rest.length), 0, liveRow ?? pin.row);
        return rest;
      },
    });

    source.value = [row("c", "C"), row("b", "B"), row("a", "A")];
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["c", "b", "a"]);

    source.value = [row("b", "B"), row("c", "C"), row("a", "A")];
    context.value = "two";
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["b", "c", "a"]);

    active.value = null;
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["b", "c", "a"]);
    expect(placement.pin.value).toBeNull();
  });

  it("drops the pin when the context hides the open row", async () => {
    const active = ref<OpenPullRequestState | null>({ key: KEY_A, ask: null });
    const context = ref("all");
    const source = ref<Row[]>([row("a", "A"), row("b", "B"), row("c", "C")]);

    const placement = useOpenRowPlacement<Row[], number>({
      current: active,
      contextKey: computed(() => context.value),
      source: computed(() => source.value),
      locate: (rows, key) => {
        const index = rows.findIndex((item) => sameKey(item.key, key));
        const found = rows[index];
        return index < 0 || found === undefined ? null : { row: found, location: index };
      },
      findLive: (key) => source.value.find((item) => sameKey(item.key, key)) ?? null,
      apply: (rows, pin: OpenRowPin<number> | null, liveRow: Row | null) => {
        if (pin === null) return rows.slice();
        const rest = rows.filter((item) => !sameKey(item.key, pin.key));
        rest.splice(Math.min(pin.location, rest.length), 0, liveRow ?? pin.row);
        return rest;
      },
    });

    source.value = [row("b", "B"), row("c", "C")];
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["a", "b", "c"]);

    context.value = "search";
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["b", "c"]);
    expect(placement.pin.value).toBeNull();
  });
});
