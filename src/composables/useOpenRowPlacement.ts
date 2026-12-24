import { computed, shallowRef, watch, type ComputedRef, type Ref } from "vue";

import type { PullRequestKey, Row } from "@/api/types";
import type { OpenPullRequestState } from "@/composables/useOpenPullRequest";
import { sameKey } from "@/lib/keys";

export interface OpenRowLocation<Location> {
  readonly row: Row;
  readonly location: Location;
}

export interface OpenRowPin<Location> {
  readonly key: PullRequestKey;
  readonly row: Row;
  readonly location: Location;
}

export interface OpenRowPlacementOptions<Source, Location> {
  readonly current: Ref<OpenPullRequestState | null>;
  /** Changes when the search, sort, group or account changes. */
  readonly contextKey: ComputedRef<string>;
  readonly source: ComputedRef<Source>;
  readonly locate: (source: Source, key: PullRequestKey) => OpenRowLocation<Location> | null;
  readonly findLive: (key: PullRequestKey) => Row | null;
  readonly apply: (
    source: Source,
    pin: OpenRowPin<Location> | null,
    liveRow: Row | null,
  ) => Source;
}

/**
 * Keeps the open row where it was while the pane is open, but only across
 * data changes. Changing the search, sorting, grouping or account clears it.
 */
export function useOpenRowPlacement<Source, Location>(
  options: OpenRowPlacementOptions<Source, Location>,
) {
  const pin = shallowRef<OpenRowPin<Location> | null>(null);
  let lastContext = options.contextKey.value;

  watch(
    [options.current, options.source, options.contextKey],
    ([active, source, context]) => {
      if (context !== lastContext) {
        lastContext = context;
        pin.value = null;
      }
      if (active === null) {
        pin.value = null;
        return;
      }
      if (pin.value !== null && sameKey(pin.value.key, active.key)) return;
      const found = options.locate(source, active.key);
      pin.value =
        found === null
          ? null
          : { key: active.key, row: found.row, location: found.location };
    },
    { immediate: true },
  );

  const displayed = computed<Source>(() => {
    const activePin = pin.value;
    const liveRow = activePin === null ? null : options.findLive(activePin.key);
    return options.apply(options.source.value, activePin, liveRow);
  });

  return { displayed, pin };
}
