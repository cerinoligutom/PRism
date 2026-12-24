import { computed, nextTick, ref, type Ref } from "vue";
import { describe, expect, it } from "vitest";

import type { Row } from "@/api/types";
import type { OpenPullRequestState } from "@/composables/useOpenPullRequest";
import { sameKey } from "@/lib/keys";
import { placeOf, putBack, type RowPlace } from "@/lib/rowPlace";
import { makeTestRow } from "@/lib/testFixtures";
import { useOpenRowPlacement } from "./useOpenRowPlacement";

const KEY_A = { account_id: 1, id: "a" };
const KEY_B = { account_id: 1, id: "b" };

function row(id: string, title: string): Row {
  return makeTestRow({ key: { account_id: 1, id }, title });
}

function placementFor(
  current: Ref<OpenPullRequestState | null>,
  context: Ref<string>,
  source: Ref<Row[]>,
  live: Ref<Row[]> = source,
) {
  return useOpenRowPlacement<Row[], RowPlace>({
    current,
    contextKey: computed(() => context.value),
    source: computed(() => source.value),
    locate: (rows, key) => {
      const index = rows.findIndex((item) => sameKey(item.key, key));
      const found = rows[index];
      return found === undefined ? null : { row: found, location: placeOf(rows, index) };
    },
    findLive: (key) => live.value.find((item) => sameKey(item.key, key)) ?? null,
    apply: (rows, pin, liveRow) =>
      pin === null ? rows.slice() : putBack(rows, liveRow ?? pin.row, pin.location),
  });
}

describe("useOpenRowPlacement", () => {
  it("keeps the open row at its place across data changes and uses live data", async () => {
    const active = ref<OpenPullRequestState | null>({ key: KEY_A, ask: null });
    const context = ref("initial");
    const source = ref<Row[]>([row("a", "A"), row("b", "B"), row("c", "C")]);
    const live = ref<Row[]>([row("a", "A"), row("b", "B"), row("c", "C")]);

    const placement = placementFor(active, context, source, live);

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

    const placement = placementFor(active, context, source);

    source.value = [row("b", "B"), row("a", "A"), row("c", "C")];
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["a", "b", "c"]);

    context.value = "two";
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["b", "a", "c"]);

    active.value = null;
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["b", "a", "c"]);
    expect(placement.pin.value).toBeNull();
  });

  it("drops the pin when the context hides the open row", async () => {
    const active = ref<OpenPullRequestState | null>({ key: KEY_A, ask: null });
    const context = ref("all");
    const source = ref<Row[]>([row("a", "A"), row("b", "B"), row("c", "C")]);

    const placement = placementFor(active, context, source);

    source.value = [row("b", "B"), row("c", "C")];
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["a", "b", "c"]);

    context.value = "search";
    await nextTick();
    expect(placement.displayed.value.map((item) => item.key.id)).toEqual(["b", "c"]);
    expect(placement.pin.value).toBeNull();
  });
});
